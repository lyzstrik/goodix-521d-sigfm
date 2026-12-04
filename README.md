# goodix521d

**Linux `libfprint` driver and guided enrollment TUI for the Goodix `27c6:521d` (GF5298) fingerprint sensor.**

[![CI](https://github.com/lyzstrik/goodix-521d-sigfm/actions/workflows/ci.yml/badge.svg)](https://github.com/lyzstrik/goodix-521d-sigfm/actions/workflows/ci.yml)
![License: LGPL-2.1-or-later](https://img.shields.io/badge/license-LGPL--2.1--or--later-blue.svg)
![Platform: Linux x86_64](https://img.shields.io/badge/platform-Linux%20x86__64-informational.svg)
![Device: 27c6:521d](https://img.shields.io/badge/USB-27c6%3A521d-success.svg)

`goodix521d` enables the Goodix GF5298 press sensor (found on laptops such as the ASUS ROG Zephyrus G14) to work natively with `fprintd` for desktop login, lockscreens, Polkit, and `sudo`. Because the sensor outputs raw 64×80 12-bit images over TLS-PSK with too small an area for minutiae-based NBIS matching, matching runs on the host using **SIGFM v2** (SIFT + RootSIFT + 2D Kabsch rigid geometric consensus).

---

## Highlights

- **SIGFM v2 Matcher (`driver/sigfm.cpp`)**: crops the 1-px dead guard border (62×78 active interior), suppresses 1-px FPN spikes, normalizes local RMS contrast, extracts 2× upscaled SIFT + RootSIFT keypoints, and scores 2D Kabsch rigid consensus (`MATCH_THRESHOLD = 15`). Genuine overlapping presses score **15–1000**, while **all 56 impostor probes** evaluated with `tools/harness` scored **0**.
- **Zero-Dependency Rust TUI (`goodix521d-enroll`)**: guided 32-stage terminal enrollment and verification tool built with zero external Cargo crates, communicating directly with `fprintd` via `libdbus-1`.
- **Offline Linux PSK Recovery (`tools/goodix521d-setup`)**: extracts the DPAPI-sealed TLS-PSK from the sensor and decrypts it offline on Linux using `impacket` and the Windows registry hives, verified against the sensor's MCU SHA-256 hash.
- **Generic OTP Fallback**: works even when modern Windows Goodix drivers do not cache `NLM1` calibration in `goodix.dat`, falling back to a generic MCU config table and capture DAC `0xc0` (`GOODIX521D_DAC_DEFAULT`).
- **Fast Verification (~0.4 s)**: tuned verify capture (`VERIFY_POLL_MS = 40`, `VERIFY_PRESS_FRAMES = 5`) paired with a 16-entry thread-safe LRU SIFT feature cache (`TEMPLATE_CACHE_MAX = 16`) keyed by template SHA-256.

---

## Hardware Compatibility & Safety

> [!CAUTION]
> **Never send an MCU soft reset to this sensor.**
> During development, sending a soft reset left the GF5298 unresponsive on both Linux and Windows until the laptop was completely powered off. This driver never writes keys or firmware and never resets the sensor; instead it drains stale replies cleanly. If your sensor ever stops responding, shut down completely, hold the power button for 15 seconds, and boot again.

| Property | Value |
|---|---|
| USB ID | `27c6:521d` (Goodix GF5298) |
| Tested hardware | ASUS ROG Zephyrus G14 (`GA401`), firmware `GFUSB_GM168SEC_APP_10019` |
| Firmware requirement | `GFUSB_GM168SEC_APP_10019` (other firmware versions are refused) |
| Windows initialization | Required at least once so the sensor holds a DPAPI-sealed TLS-PSK |
| Upstream `libfprint` | `v1.94.10` (`PRINT_VERSION 2`, `ENROLL_STAGES = 32`) |

---

## Installation

### Arch Linux (Prebuilt Package / PKGBUILD)

#### Option 1: One-command prebuilt install (recommended)

Download and install the prebuilt `.pkg.tar.zst` directly from [GitHub Releases](https://github.com/lyzstrik/goodix-521d-sigfm/releases/latest) (replaces stock `libfprint` cleanly in `/usr/lib/`):

```sh
URL=$(curl -s https://api.github.com/repos/lyzstrik/goodix-521d-sigfm/releases/latest \
  | grep -o 'https://[^"]*\.pkg\.tar\.zst' | head -n1)
sudo pacman -U "$URL"
```

Or download `libfprint-goodix521d-git-*.pkg.tar.zst` manually from [Releases](https://github.com/lyzstrik/goodix-521d-sigfm/releases) and run:

```sh
sudo pacman -U ./libfprint-goodix521d-git-*.pkg.tar.zst
```

#### Option 2: Build locally with `makepkg`

```sh
git clone https://github.com/lyzstrik/goodix-521d-sigfm.git
cd goodix-521d-sigfm/packaging/arch
makepkg -si
```

Both methods install the patched `libfprint-2.so` into `/usr/lib/`, `goodix521d-enroll` and `goodix521d-setup` into `/usr/bin/`, shell completions for `bash`/`zsh`/`fish`, and helper scripts under `/usr/lib/goodix521d/`. (See [`packaging/arch/README.md`](packaging/arch/README.md) for AUR notes and migrating off a manual `/usr/local/lib` install.)

### Fedora / RPM (COPR / `rpmbuild`)

Build an RPM package from [`packaging/rpm/libfprint-goodix521d.spec`](packaging/rpm/libfprint-goodix521d.spec) (see [`packaging/rpm/README.md`](packaging/rpm/README.md) for COPR instructions):

```sh
sudo dnf install rpm-build rpmdevtools spectool dnf-plugins-core
rpmdev-setuptree
sudo dnf builddep packaging/rpm/libfprint-goodix521d.spec
spectool -g -C ~/rpmbuild/SOURCES packaging/rpm/libfprint-goodix521d.spec
cp packaging/rpm/libfprint-goodix521d.spec ~/rpmbuild/SPECS/
rpmbuild -ba ~/rpmbuild/SPECS/libfprint-goodix521d.spec
sudo dnf install --allowerasing ~/rpmbuild/RPMS/x86_64/libfprint-goodix521d-1.94.10-1.*.x86_64.rpm
```

### Debian / Ubuntu (`.deb`)

Download the prebuilt `.deb` and `goodix521d-enroll` binary from [GitHub Releases](https://github.com/lyzstrik/goodix-521d-sigfm/releases), or build the `.deb` locally with [`packaging/debian/build-deb.sh`](packaging/debian/build-deb.sh):

```sh
sudo apt install git meson ninja-build gcc g++ pkg-config \
  libglib2.0-dev libgusb-dev libgudev-1.0-dev libpixman-1-dev libssl-dev \
  libopencv-features2d-dev libopencv-imgproc-dev libopencv-core-dev \
  libdbus-1-dev dpkg-dev fakeroot cargo
bash packaging/debian/build-deb.sh --build
sudo apt install ./packaging/debian/libfprint-goodix521d_1.94.10-1_amd64.deb
```

The `.deb` installs `libfprint-2.so` into `/usr/local/lib/` with `/etc/ld.so.conf.d/goodix-521d.conf` and a `fprintd.service` `LD_LIBRARY_PATH` override so distro `libfprint-2-2` package dependencies stay intact.

### From Source

```sh
# Debian/Ubuntu build dependencies (install cargo as well for goodix521d-enroll):
sudo apt install git meson ninja-build gcc g++ pkg-config \
  libglib2.0-dev libgusb-dev libgudev-1.0-dev libpixman-1-dev libssl-dev \
  libopencv-features2d-dev libopencv-imgproc-dev libopencv-core-dev \
  libdbus-1-dev

./build.sh
sudo ./install.sh
```

---

## Quick Setup

### 1. Provision the TLS PSK (`/etc/goodix-521d/psk`, mode `0600`)

#### Option A: Linux-only offline recovery (recommended)

With your Windows partition mounted (e.g. at `/mnt/win`), `goodix521d-setup` reads the DPAPI blob from the sensor, decrypts it offline via `impacket`, verifies its SHA-256 against the sensor's MCU hash, and installs `/etc/goodix-521d/psk` (plus `otp.bin` if an `NLM1` block is present in `ProgramData/Goodix/goodix.dat`):

```sh
# Arch: sudo pacman -S python-pyusb impacket
# Debian/Ubuntu: sudo apt install python3-usb python3-impacket
sudo goodix521d-setup --windows /mnt/win
# Or from a git checkout:
sudo ./tools/goodix521d-setup --windows /mnt/win
```

#### Option B: Unseal on Windows

1. Dump the sealed DPAPI blob and MCU hash on Linux:
   ```sh
   sudo systemctl stop fprintd
   sudo python3 tools/read_sealed_key.py goodix-psk
   ```
2. Copy `goodix-psk/`, `tools/windows/unseal_psk.ps1`, and `tools/windows/run_child.cmd` to `C:\goodix-psk` on Windows and run in an **Administrator** PowerShell:
   ```powershell
   cd C:\goodix-psk
   powershell -ExecutionPolicy Bypass -File .\unseal_psk.ps1
   ```
3. Install the unsealed `goodix.psk` on Linux:
   ```sh
   sudo goodix521d-setup --psk /mnt/win/goodix-psk/goodix.psk
   ```

#### Option C: Linux-only machine (no Windows partition — experimental Docker KVM)

> [!WARNING]
> **Experimental — Linux-only machines only.** Do **not** run this on a dual-boot machine where you still use fingerprint login in Windows: initializing the sensor inside a disposable Windows VM provisions a new PSK and **overwrites the existing Windows PSK**, breaking fingerprint authentication on your real Windows install until re-initialized there. If you have a Windows partition, use **Option A** instead.

On `27c6:521d` (`GFUSB_GM168SEC_APP_10019`), the sensor's per-unit TLS PSK is provisioned through Goodix's Windows driver (`Wbdi.dll`). Direct Linux PSK flashing is intentionally unsupported here because flash writes and MCU resets risk bricking this chip.

If you do not have Windows installed, [`tools/provision_psk_docker.sh`](tools/provision_psk_docker.sh) automates the entire lifecycle using a disposable [`dockurr/windows`](https://github.com/dockur/windows) KVM container (Windows 10 Enterprise LTSC) with USB passthrough:

```sh
# Arch Linux prerequisites (requires KVM enabled in BIOS/UEFI):
sudo pacman -S docker python-pyusb impacket
sudo systemctl start docker

# Run the automated disposable Windows provisioning flow:
sudo /usr/lib/goodix521d/provision_psk_docker.sh --purge-image
# Or from a git checkout (optionally pass extracted Goodix .inf driver folder):
sudo ./tools/provision_psk_docker.sh --driver-dir /path/to/goodix-driver --purge-image
```

What it does automatically:
1. Boots a temporary unattended Windows 10 LTSC KVM VM inside Docker with USB passthrough of `27c6:521d` (accessible at `http://127.0.0.1:8006`).
2. Installs the Goodix driver (automatically via `pnputil` if `--driver-dir` is given, or via Windows Update in the web viewer) so the sensor seals a fresh PSK.
3. Shuts down the VM cleanly, mounts its raw `data.img` disk read-only via `losetup`, decrypts and verifies `/etc/goodix-521d/psk` offline via `goodix521d-setup` + `impacket` (no PowerShell needed).
4. Unmounts, removes the container, deletes the temporary VM disk (and removes the Docker image with `--purge-image`). Back up `/etc/goodix-521d/psk` offline once done.

#### Optional: `otp.bin` and DAC overrides

`/etc/goodix-521d/otp.bin` is optional. When absent, the driver uses its generic MCU config table with capture DAC `0xc0` (`GOODIX521D_DAC_DEFAULT`). You can override the capture DAC (`0..0x1ff`) via:

- `sudo goodix521d-setup --dac 0xc0` (writes `/etc/goodix-521d/dac`, mode `0600`), or
- the `GOODIX_521D_DAC` environment variable (1 value or 4 comma/space-separated values).

`tools/read_otp_sensor.py` can also query command `0xa6` from the sensor directly.

### 2. Enroll Your Fingerprints (`goodix521d-enroll`)

```sh
sudo systemctl restart fprintd
goodix521d-enroll
```

If no desktop Polkit authentication agent is active, run `sudo goodix521d-enroll`.

```sh
goodix521d-enroll --verify   # verify against an enrolled finger
```

Standard `fprintd-enroll` and `fprintd-verify` work as well.

> [!TIP]
> **Coverage across all 32 stages matters most.** Each press captures a small patch of the fingertip. Deliberately cover the center, tip, left/right edges, base, and slightly rotated angles across the 32 stages.

### 3. PAM Integration (Password Fallback)

On Arch Linux, [`tools/setup_pam.sh`](tools/setup_pam.sh) configures `pam_fprintd.so max-tries=3 timeout=10` for `sudo`, `hyprlock`, `greetd`, and `polkit-1` while preserving password fallback and one-time `.bak` backups:

```sh
sudo ./tools/setup_pam.sh
# Or when installed from a package:
sudo /usr/lib/goodix521d/setup_pam.sh
# Restore backups:
sudo /usr/lib/goodix521d/setup_pam.sh --uninstall
```

For `sudo` or custom PAM stacks (Debian/Ubuntu `pam-auth-update`, Fedora `authselect enable-feature with-fingerprint`), keep password fallback bounded with `max-tries=3 timeout=10`:

```pam
auth sufficient pam_fprintd.so max-tries=3 timeout=10
```

---

## Project Layout

| Path | Purpose |
|---|---|
| [`driver/`](driver/) | `libfprint` driver (`goodix521d.c`), MCU/DAC config (`goodix521d_config.{c,h}`), SIGFM v2 matcher (`sigfm.{cpp,h}`) |
| [`enroll-tui/`](enroll-tui/) | Zero-crate Rust TUI (`goodix521d-enroll`) for guided enrollment & verification |
| [`tools/`](tools/) | `goodix521d-setup`, offline Linux PSK recovery, disposable Docker Windows provisioning (`provision_psk_docker.sh`), OTP helpers, PAM helper, offline `harness.cpp`, Windows unseal scripts |
| [`packaging/arch/`](packaging/arch/) | Arch Linux AUR `PKGBUILD`, `.install` hooks, and guide |
| [`packaging/debian/`](packaging/debian/) | Debian/Ubuntu `.deb` builder (`build-deb.sh`) |
| [`packaging/rpm/`](packaging/rpm/) | Fedora/COPR RPM spec (`libfprint-goodix521d.spec`) and guide |
| [`.github/workflows/`](.github/workflows/) | CI (`ci.yml`) and tag release pipeline (`release.yml`) |
| [`libfprint-v1.94.10.patch`](libfprint-v1.94.10.patch) | Registers `goodix521d` and OpenCV/OpenSSL dependencies in `libfprint` `v1.94.10` |
| [`build.sh`](build.sh), [`install.sh`](install.sh) | Source build and `/usr/local/lib` installation scripts |

---

## Uninstall

If installed from source (`./install.sh`):

```sh
sudo ninja -C libfprint/build uninstall && sudo ldconfig
sudo rm -f /usr/local/bin/goodix521d-enroll \
  /usr/local/share/bash-completion/completions/goodix521d-enroll \
  /usr/local/share/zsh/site-functions/_goodix521d-enroll \
  /usr/local/share/fish/vendor_completions.d/goodix521d-enroll.fish
sudo rm -f /etc/ld.so.conf.d/goodix-521d.conf /etc/systemd/system/fprintd.service.d/override.conf
sudo systemctl daemon-reload
sudo rm -rf /etc/goodix-521d
```

If installed via a distro package, uninstall `libfprint-goodix521d` / `libfprint-goodix521d-git` with your package manager (and reinstall distro `libfprint` on Arch/Fedora if needed).

---

## Credits

- [goodix-fp-linux-dev/goodix-fp-dump](https://github.com/goodix-fp-linux-dev/goodix-fp-dump): the USB protocol and image format.
- [goodix-fp-linux-dev/sigfm](https://github.com/goodix-fp-linux-dev/sigfm): the matching algorithm (MIT).
- [jitendradara12/goodix-5e0a](https://github.com/jitendradara12/goodix-5e0a) and [its write-up](https://jitendra.is-a.dev/writings/goodix-blog/): getting the DPAPI-sealed key out of Windows.
- [neodyme: fingerprint reversing](https://neodyme.io/en/blog/fingerprint_reversing/)
- [libfprint](https://gitlab.freedesktop.org/libfprint/libfprint)

## License

LGPL-2.1-or-later, like `libfprint` (see [`LICENSE`](LICENSE)).
