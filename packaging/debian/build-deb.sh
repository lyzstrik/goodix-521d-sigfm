#!/usr/bin/env bash
# Build a Debian/Ubuntu .deb package (libfprint-goodix521d_<ver>_amd64.deb)
# from ./libfprint/build and ./enroll-tui/target/release/goodix521d-enroll.
#
# Installs libfprint-2.so* under /usr/local/lib + /etc/ld.so.conf.d +
# fprintd systemd override so distro libfprint-2-2 apt dependencies stay intact.
set -euo pipefail

SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ROOT=$(cd "$SCRIPT_DIR/../.." && pwd)

VERSION="1.94.10-1"
ARCH="amd64"
DO_BUILD=0
OUT_DIR="$SCRIPT_DIR"

usage() {
    cat <<'EOF'
Usage: packaging/debian/build-deb.sh [OPTIONS]

Options:
  --build          Run ./build.sh before packaging
  --version VER    Package version (default: 1.94.10-1)
  --outdir DIR     Output directory for the .deb (default: packaging/debian)
  -h, --help       Show this help message
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --build)
            DO_BUILD=1
            shift
            ;;
        --version)
            [ $# -ge 2 ] || { echo "error: --version requires a value" >&2; exit 2; }
            VERSION=$2
            shift 2
            ;;
        --outdir)
            [ $# -ge 2 ] || { echo "error: --outdir requires a value" >&2; exit 2; }
            OUT_DIR=$2
            shift 2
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

command -v dpkg-deb >/dev/null 2>&1 || {
    echo "error: dpkg-deb not found (install dpkg)" >&2
    exit 1
}

if [ "$DO_BUILD" -eq 1 ]; then
    "$ROOT/build.sh"
fi

LIB_DIR="$ROOT/libfprint/build/libfprint"
LIB_SO="$LIB_DIR/libfprint-2.so.2.0.0"
ENROLL_BIN="$ROOT/enroll-tui/target/release/goodix521d-enroll"

if [ ! -f "$LIB_SO" ]; then
    echo "error: missing $LIB_SO (run ./build.sh first or pass --build)" >&2
    exit 1
fi
if [ ! -f "$ENROLL_BIN" ]; then
    echo "error: missing $ENROLL_BIN (build enroll-tui or pass --build)" >&2
    exit 1
fi

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

install -d -m 755 \
    "$STAGE/DEBIAN" \
    "$STAGE/usr/local/lib" \
    "$STAGE/etc/ld.so.conf.d" \
    "$STAGE/etc/systemd/system/fprintd.service.d" \
    "$STAGE/usr/bin" \
    "$STAGE/usr/lib/goodix521d" \
    "$STAGE/usr/share/goodix521d/windows" \
    "$STAGE/usr/share/bash-completion/completions" \
    "$STAGE/usr/share/zsh/site-functions" \
    "$STAGE/usr/share/fish/vendor_completions.d" \
    "$STAGE/usr/share/doc/libfprint-goodix521d"

install -m 755 "$LIB_SO" "$STAGE/usr/local/lib/libfprint-2.so.2.0.0"
ln -s "libfprint-2.so.2.0.0" "$STAGE/usr/local/lib/libfprint-2.so.2"
ln -s "libfprint-2.so.2" "$STAGE/usr/local/lib/libfprint-2.so"

printf '%s\n' '/usr/local/lib' > "$STAGE/etc/ld.so.conf.d/goodix-521d.conf"
chmod 644 "$STAGE/etc/ld.so.conf.d/goodix-521d.conf"

cat > "$STAGE/etc/systemd/system/fprintd.service.d/override.conf" <<'EOF'
[Service]
Environment=LD_LIBRARY_PATH=/usr/local/lib
EOF
chmod 644 "$STAGE/etc/systemd/system/fprintd.service.d/override.conf"

install -m 755 "$ENROLL_BIN" "$STAGE/usr/bin/goodix521d-enroll"
install -m 755 "$ROOT/tools/goodix521d-setup" "$STAGE/usr/bin/goodix521d-setup"

install -m 644 "$ROOT/enroll-tui/completions/goodix521d-enroll.bash" \
    "$STAGE/usr/share/bash-completion/completions/goodix521d-enroll"
install -m 644 "$ROOT/enroll-tui/completions/_goodix521d-enroll" \
    "$STAGE/usr/share/zsh/site-functions/_goodix521d-enroll"
install -m 644 "$ROOT/enroll-tui/completions/goodix521d-enroll.fish" \
    "$STAGE/usr/share/fish/vendor_completions.d/goodix521d-enroll.fish"

install -m 755 -t "$STAGE/usr/lib/goodix521d" \
    "$ROOT/tools/read_sealed_key.py" \
    "$ROOT/tools/extract_otp.py" \
    "$ROOT/tools/read_otp_sensor.py" \
    "$ROOT/tools/recover_psk_linux.sh" \
    "$ROOT/tools/provision_psk_docker.sh" \
    "$ROOT/tools/setup_pam.sh"

install -m 644 -t "$STAGE/usr/share/goodix521d/windows" \
    "$ROOT/tools/windows/unseal_psk.ps1" \
    "$ROOT/tools/windows/run_child.cmd"

install -m 644 "$ROOT/LICENSE" "$STAGE/usr/share/doc/libfprint-goodix521d/copyright"

cat > "$STAGE/DEBIAN/conffiles" <<'EOF'
/etc/ld.so.conf.d/goodix-521d.conf
/etc/systemd/system/fprintd.service.d/override.conf
EOF
chmod 644 "$STAGE/DEBIAN/conffiles"

INSTALLED_SIZE=$(du -sk --exclude="$STAGE/DEBIAN" "$STAGE" | awk '{print $1}')

cat > "$STAGE/DEBIAN/control" <<EOF
Package: libfprint-goodix521d
Version: ${VERSION}
Section: libs
Priority: optional
Architecture: ${ARCH}
Installed-Size: ${INSTALLED_SIZE}
Maintainer: lyzstrik <c.jeammot@gmail.com>
Homepage: https://github.com/lyzstrik/goodix-521d-sigfm
Depends: libc6, libglib2.0-0t64 | libglib2.0-0, libgusb2, libgudev-1.0-0, libpixman-1-0, libssl3t64 | libssl3, libstdc++6, libopencv-features2d410 | libopencv-features2d406t64 | libopencv-features2d406 | libopencv-features2d4.5d | libopencv-features2d-dev
Recommends: fprintd, python3-usb, python3-impacket
Description: Goodix 27c6:521d SIGFM fingerprint driver and enrollment TUI
 Patched libfprint 1.94.10 with the Goodix 27c6:521d (GF5298) TLS-PSK + SIGFM
 driver installed in /usr/local/lib alongside goodix521d-enroll and
 goodix521d-setup so distribution libfprint-2-2 dependencies remain intact.
EOF
chmod 644 "$STAGE/DEBIAN/control"

cat > "$STAGE/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e

ldconfig
if command -v systemctl >/dev/null 2>&1; then
    systemctl daemon-reload >/dev/null 2>&1 || true
fi

cat <<'MSG'
==> goodix521d post-install setup:
  1. Provision your sensor's TLS PSK (and OTP calibration):
       sudo goodix521d-setup --windows /mnt/win
     Or unseal on Windows using /usr/share/goodix521d/windows/, then run:
       sudo goodix521d-setup --psk goodix.psk

  2. Restart fprintd and enroll your fingerprint:
       sudo systemctl restart fprintd && goodix521d-enroll

  3. Enable fingerprint auth in PAM on Debian/Ubuntu:
       sudo pam-auth-update
MSG
EOF
chmod 755 "$STAGE/DEBIAN/postinst"

cat > "$STAGE/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e

ldconfig
if command -v systemctl >/dev/null 2>&1; then
    systemctl daemon-reload >/dev/null 2>&1 || true
fi
EOF
chmod 755 "$STAGE/DEBIAN/postrm"

mkdir -p "$OUT_DIR"
OUT_DEB="$OUT_DIR/libfprint-goodix521d_${VERSION}_${ARCH}.deb"
dpkg-deb --root-owner-group --build "$STAGE" "$OUT_DEB"
echo "Built $OUT_DEB"
