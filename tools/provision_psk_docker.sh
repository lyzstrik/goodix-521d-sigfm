#!/usr/bin/env bash
# Provision and extract the Goodix 27c6:521d TLS PSK on a Linux-only machine
# (no Windows partition) using a disposable KVM Windows container (dockurr/windows).
#
# Flow:
#   1. Stops fprintd and boots an unattended Windows 10 LTSC KVM VM in Docker
#      with USB passthrough of 27c6:521d.
#   2. Installs the Goodix Windows driver (automatically if --driver-dir is
#      provided, or via Windows Update / Device Manager at http://localhost:8006)
#      so the sensor generates and DPAPI-seals a fresh TLS PSK.
#   3. Stops the VM cleanly, mounts its raw disk image (data.img) read-only via
#      losetup, and runs goodix521d-setup --windows to decrypt and install
#      /etc/goodix-521d/psk (verified against the sensor's SHA-256 hash).
#   4. Unmounts, removes the container, and deletes the temporary VM disk so
#      no Windows installation remains on the host.
#
# Usage:
#   sudo ./tools/provision_psk_docker.sh [--driver-dir /path/to/goodix-driver]
#   sudo ./tools/provision_psk_docker.sh --help
set -euo pipefail

SELF_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
CONTAINER="goodix521d-winvm"
IMAGE="dockurr/windows"
WIN_VERSION="10l"
RAM_SIZE="4G"
CPU_CORES="4"
DISK_SIZE="24G"
WORK_DIR="/tmp/goodix521d-winvm"
DRIVER_DIR=""
EXTRACT_ONLY=0
KEEP_VM=0
PURGE_IMAGE=0

LOOP_DEV=""
MOUNT_DIR=""

usage() {
    cat <<'EOF'
Usage:
  sudo provision_psk_docker.sh [OPTIONS]

Provision and extract the Goodix 27c6:521d TLS PSK without a Windows dual-boot
by running a disposable dockurr/windows KVM container with USB passthrough.

WARNING (experimental): Do NOT run this if you have a working Windows dual-boot
and want to keep fingerprint login there — initializing the sensor in a new VM
overwrites the sensor's existing PSK. Use 'goodix521d-setup --windows /mnt/win'
for dual-boot machines instead.

Options:
  --driver-dir DIR   Folder containing extracted Goodix Windows driver files
                     (.inf/.sys/.dll); auto-installed via pnputil on first boot
  --version VER      dockurr/windows VERSION (default: 10l = Windows 10 LTSC;
                     alternatives: 11, 10e, tiny10)
  --work DIR         Working directory for temporary VM disk (default: /tmp/goodix521d-winvm)
  --ram SIZE         VM RAM allocation (default: 4G)
  --cpus N           VM CPU cores (default: 4)
  --extract-only     Skip booting the VM; extract PSK from existing --work/storage/data.img
  --keep-vm          Keep temporary --work directory after successful extraction
  --purge-image      Also remove the dockurr/windows Docker image after cleanup
  -h, --help         Show this help message

Prerequisites (Arch Linux):
  sudo pacman -S docker python-pyusb impacket
  sudo systemctl start docker
  (KVM virtualization /dev/kvm must be enabled in BIOS/UEFI)
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --driver-dir)
            [ $# -ge 2 ] || { echo "error: --driver-dir requires a path" >&2; exit 2; }
            DRIVER_DIR=$2; shift 2
            ;;
        --version)
            [ $# -ge 2 ] || { echo "error: --version requires a value" >&2; exit 2; }
            WIN_VERSION=$2; shift 2
            ;;
        --work)
            [ $# -ge 2 ] || { echo "error: --work requires a path" >&2; exit 2; }
            WORK_DIR=$2; shift 2
            ;;
        --ram)
            [ $# -ge 2 ] || { echo "error: --ram requires a value" >&2; exit 2; }
            RAM_SIZE=$2; shift 2
            ;;
        --cpus)
            [ $# -ge 2 ] || { echo "error: --cpus requires a value" >&2; exit 2; }
            CPU_CORES=$2; shift 2
            ;;
        --extract-only)
            EXTRACT_ONLY=1; shift
            ;;
        --keep-vm)
            KEEP_VM=1; shift
            ;;
        --purge-image)
            PURGE_IMAGE=1; shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "error: unknown option: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

[ "$(id -u)" -eq 0 ] || { echo "run as root: sudo $0" >&2; exit 1; }

find_setup_tool() {
    if [ -x "$SELF_DIR/goodix521d-setup" ]; then
        printf '%s\n' "$SELF_DIR/goodix521d-setup"
    elif command -v goodix521d-setup >/dev/null 2>&1; then
        command -v goodix521d-setup
    else
        echo "error: goodix521d-setup not found" >&2
        exit 1
    fi
}

cleanup_mounts() {
    if [ -n "$MOUNT_DIR" ] && mountpoint -q "$MOUNT_DIR" 2>/dev/null; then
        umount "$MOUNT_DIR" 2>/dev/null || true
    fi
    if [ -n "$LOOP_DEV" ]; then
        losetup -d "$LOOP_DEV" 2>/dev/null || true
        LOOP_DEV=""
    fi
}
trap cleanup_mounts EXIT INT TERM

SETUP_BIN=$(find_setup_tool)

command -v losetup >/dev/null 2>&1 || { echo "error: losetup not found (install util-linux)" >&2; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "error: python3 not found" >&2; exit 1; }
python3 -c 'import usb.core' 2>/dev/null || {
    echo "error: pyusb required (Arch: sudo pacman -S python-pyusb)" >&2
    exit 1
}
python3 -c 'import impacket' 2>/dev/null || {
    echo "error: impacket required (Arch: sudo pacman -S impacket)" >&2
    exit 1
}

if command -v lsusb >/dev/null 2>&1 && ! lsusb -d 27c6:521d >/dev/null 2>&1; then
    echo "error: Goodix 27c6:521d USB sensor not found (lsusb -d 27c6:521d)" >&2
    exit 1
fi

if [ -n "$DRIVER_DIR" ] && [ ! -d "$DRIVER_DIR" ]; then
    echo "error: --driver-dir not found: $DRIVER_DIR" >&2
    exit 1
fi

if command -v systemctl >/dev/null 2>&1; then
    systemctl stop fprintd 2>/dev/null || true
fi

mkdir -p "$WORK_DIR/storage" "$WORK_DIR/oem" "$WORK_DIR/mnt"
chmod 700 "$WORK_DIR"

if [ "$EXTRACT_ONLY" -eq 0 ]; then
    command -v docker >/dev/null 2>&1 || {
        echo "error: docker not found (Arch: sudo pacman -S docker && sudo systemctl start docker)" >&2
        exit 1
    }
    [ -e /dev/kvm ] || {
        echo "error: /dev/kvm not found — enable Intel VT-x / AMD-V in BIOS/UEFI" >&2
        exit 1
    }
    docker info >/dev/null 2>&1 || {
        echo "error: Docker daemon not running (run: sudo systemctl start docker)" >&2
        exit 1
    }

    rm -rf "$WORK_DIR/oem/driver"
    if [ -n "$DRIVER_DIR" ]; then
        cp -a "$DRIVER_DIR" "$WORK_DIR/oem/driver"
    fi

    cat > "$WORK_DIR/oem/install.bat" <<'BAT'
@echo off
echo [*] Goodix 27c6:521d provisioning helper
if exist C:\OEM\driver (
    echo [*] Installing Goodix driver from C:\OEM\driver...
    pnputil /add-driver C:\OEM\driver\*.inf /subdirs /install
)
sc config WbioSrvc start= auto >nul 2>&1
net start WbioSrvc >nul 2>&1
echo [*] Windows Biometric Service started.
BAT

    docker rm -f "$CONTAINER" >/dev/null 2>&1 || true

    echo "[!] WARNING: Initializing the sensor in this disposable VM will overwrite"
    echo "    any existing Windows dual-boot PSK (use goodix521d-setup --windows /mnt/win"
    echo "    instead if you still use fingerprint login on a Windows partition)."
    echo "[*] Starting disposable Windows ($WIN_VERSION) KVM container with USB passthrough (27c6:521d)..."
    echo "    First run downloads the Windows ISO (~4-5 GB) and installs unattended (~5-8 min)."
    docker run -d \
        --name "$CONTAINER" \
        --device /dev/kvm \
        --device /dev/net/tun \
        --device /dev/bus/usb \
        --cap-add NET_ADMIN \
        -p 127.0.0.1:8006:8006 \
        -e "VERSION=$WIN_VERSION" \
        -e "RAM_SIZE=$RAM_SIZE" \
        -e "CPU_CORES=$CPU_CORES" \
        -e "DISK_SIZE=$DISK_SIZE" \
        -e "DISK_FMT=raw" \
        -e "ARGUMENTS=-device usb-host,vendorid=0x27c6,productid=0x521d" \
        -v "$WORK_DIR/storage:/storage" \
        -v "$WORK_DIR/oem:/oem" \
        "$IMAGE" >/dev/null

    cat <<EOF

===========================================================================
  Windows VM is booting. Open the web viewer in your browser:
    http://127.0.0.1:8006

  Wait for unattended Windows installation to reach the desktop, then:
EOF
    if [ -n "$DRIVER_DIR" ]; then
        cat <<'EOF'
    1. Your driver in --driver-dir is auto-installed via C:\OEM\install.bat.
    2. Open Device Manager -> Biometric devices and verify the Goodix
       fingerprint sensor is listed without a warning icon.
EOF
    else
        cat <<'EOF'
    1. Install the Goodix fingerprint driver inside the VM (via Settings ->
       Windows Update -> Optional updates, or by running your laptop vendor's
       Goodix fingerprint installer).
    2. Open Device Manager -> Biometric devices and verify the Goodix
       fingerprint sensor is listed without a warning icon (this triggers
       Goodix Wbdi.dll to provision and DPAPI-seal a fresh PSK).
EOF
    fi
    cat <<'EOF'
    3. Shut down Windows cleanly from Start -> Power -> Shut down (or press
       Enter here to send an ACPI shutdown automatically).
===========================================================================
EOF
    printf "Press Enter once the Goodix sensor is initialized in Windows... "
    read -r _

    echo "[*] Stopping Windows VM cleanly (flushing NTFS disk image)..."
    docker stop -t 120 "$CONTAINER" >/dev/null 2>&1 || true
    docker rm -f "$CONTAINER" >/dev/null 2>&1 || true
fi

DATA_IMG="$WORK_DIR/storage/data.img"
if [ ! -f "$DATA_IMG" ]; then
    echo "error: raw VM disk image not found at $DATA_IMG" >&2
    exit 1
fi

echo "[*] Attaching $DATA_IMG read-only..."
LOOP_DEV=$(losetup -f -P --read-only --show "$DATA_IMG")
udevadm settle 2>/dev/null || sleep 1

MOUNT_DIR="$WORK_DIR/mnt"
WIN_FOUND=0
for part in "${LOOP_DEV}"p*; do
    [ -b "$part" ] || continue
    if mount -o ro "$part" "$MOUNT_DIR" 2>/dev/null; then
        if [ -f "$MOUNT_DIR/Windows/System32/config/SYSTEM" ] && \
           [ -f "$MOUNT_DIR/Windows/System32/config/SECURITY" ]; then
            echo "[+] Found Windows partition on $part"
            WIN_FOUND=1
            break
        fi
        umount "$MOUNT_DIR" 2>/dev/null || true
    fi
done

if [ "$WIN_FOUND" -ne 1 ]; then
    echo "error: could not locate Windows partition inside $DATA_IMG" >&2
    echo "hint: ensure Windows finished installing and shut down cleanly (not hibernated)." >&2
    exit 1
fi

echo "[*] Extracting and verifying TLS PSK from VM hives + physical sensor..."
if "$SETUP_BIN" --windows "$MOUNT_DIR"; then
    cleanup_mounts
    if [ "$KEEP_VM" -eq 0 ]; then
        echo "[*] Removing temporary Windows VM files ($WORK_DIR)..."
        rm -rf "$WORK_DIR"
    else
        echo "[*] Kept VM directory at $WORK_DIR (--keep-vm)"
    fi
    if [ "$PURGE_IMAGE" -eq 1 ] && command -v docker >/dev/null 2>&1; then
        echo "[*] Removing Docker image $IMAGE..."
        docker rmi "$IMAGE" >/dev/null 2>&1 || true
    fi
    echo
    echo "[+] All done! Windows VM removed and /etc/goodix-521d/psk installed."
    echo "    Tip: back up /etc/goodix-521d/psk offline so you never need Windows again."
    echo "    Next: goodix521d-enroll"
else
    echo >&2
    echo "error: PSK extraction failed. The VM disk was preserved at $WORK_DIR." >&2
    echo "       Make sure the Goodix driver initialized the sensor inside Windows," >&2
    echo "       then re-run with --work $WORK_DIR (or --extract-only)." >&2
    exit 1
fi
