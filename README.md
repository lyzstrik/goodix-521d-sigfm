<div align="center">

# goodix-521d-sigfm

**Linux `libfprint` driver for the Goodix `27c6:521d` (GF5298) fingerprint sensor**
with a high-recall **SIGFM v2** matcher, minimalist **Rust TUI** (`goodix521d-enroll`), offline Linux PSK recovery, and prebuilt packages.

[![CI](https://github.com/lyzstrik/goodix-521d-sigfm/actions/workflows/ci.yml/badge.svg)](https://github.com/lyzstrik/goodix-521d-sigfm/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/lyzstrik/goodix-521d-sigfm?color=blue)](https://github.com/lyzstrik/goodix-521d-sigfm/releases/latest)
[![License](https://img.shields.io/badge/license-LGPL--2.1--or--later-green)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Linux%20x86__64-lightgrey)](https://github.com/lyzstrik/goodix-521d-sigfm)
[![Device](https://img.shields.io/badge/USB-27c6%3A521d%20GF5298-informational)](https://github.com/lyzstrik/goodix-521d-sigfm)

[Installation](#installation) • [Quick Setup](#quick-setup) • [Benchmarks](#benchmarks) • [Troubleshooting & FAQ](#troubleshooting--faq) • [Architecture](#how-it-works)

</div>

---

A drop-in [libfprint](https://fprint.freedesktop.org/) (`v1.94.10`) driver for the **Goodix GF5298** (`27c6:521d`) capacitive press sensor found in laptops such as the **ASUS ROG Zephyrus G14 (`GA401`)**. Works seamlessly with `fprintd` for `sudo`, `hyprlock`, `greetd`, `GDM`, `SDDM`, and `polkit`.

```text
                             Right index (lyzi)

                                    ⣀⣀ ⢀
                                ⣀⢀⡴⠋⣡⡤⠶⠶⢤⣅⠂⢀
                               ⡰⢡⠞⣠⠛⣡⠴⠒⠒⠶⣌⡙⣄⢣
                            ⢀⠎⡼⢡⢋⡜⣡⠞⣡⠖⠛⠛⠳⣄⠳⡘⡆⢇⢳
                           ⢀⠎⡼⢡⢃⡞⣰⢃⠞⡡⠚⣉⡙⢳⡌⣇⢳⢸⠘⡌⡆
                           ⡜⢸⢁⡏⡼⢰⢃⠏⡜⣱⠛⣉⠙⡆⢳⢸⠘⡆⡇⢧⢸⠘⡀
                           ⡇⡏⣸⢰⠃⡇⡞⢸⢰⠃⡞⡉⡇⡹⢸⢸ ⡇⣷⢸⠘⡇⡇
                          ⢸⡇⡇⡏⢸⢸⠁⡇⢿⠸⣆⠳⠖⣡⢃⡏⡼⢰⠇⡟⢸⢠⡇⡇
                           ⡇⡇⣇⢸⠸⡄⢧⠘⢦⣉⣛⣋⡥⢎⡴⢃⡞⣰⠃⡞⣸⢠⡇
                          ⠐⠁⡇⢻⡘⢆⡑⠬⣙⣒⣂⣀⣒⣒⠭⠔⣫⠴⣃⡾⢁⡟⠸⠃
                            ⢿⣌⡓⠦⠭⠕⣒⣒⣒⣒⡒⠢⠭⠭⣒⣊⡥⠶⠛⠁
                            ⠠⣬⡭⠭⠭⠭⠭⠥⠬⠭⠭⠭⠭⠭⠒⠒⠒⠚⠛⠋
                              ⠒⣒⣋⣉⣉⣉⣉⣉⣩⣭⣭⣭⣭⣭⣉⠉⠁
                                 ⠤⠤⣤⣤⣤⣤⣤⣤⣤⠤

                      ← Left edge  Roll slightly left
                        ━━━━━━━─────────────  12/32
                                 q quit
```

> [!CAUTION]
> **Hardware safety:** This driver never writes keys or firmware and **never resets the sensor**. An MCU soft reset sent during development left this chip unresponsive in both Linux and Windows until a full power-off. If the sensor ever stops responding: shut down completely, hold the power button for 15 seconds, then boot again.

---

## Highlights

- **SIGFM v2 Matcher** — Crops the sensor's 1-px dead guard border, applies Gaussian band-pass + local RMS contrast normalization, extracts 2× upscaled SIFT + RootSIFT descriptors, and scores via bidirectional Lowe ratio + 2D Kabsch rigid consensus (`MATCH_THRESHOLD = 15`, `PRINT_VERSION = 2`).
- **Fast Verification (~0.4 s)** — Thread-safe 16-entry LRU cache keeps template SIFT features in `fprintd` memory across opens, paired with a snappier 5-frame / 80 ms verification capture budget.
- **Minimalist Rust TUI (`goodix521d-enroll`)** — Zero external crates (native `libdbus-1` + `termios`), progressive Unicode Braille fingerprint art across 6 anatomical zones, `--verify` mode, `$SUDO_USER` auto-detection, and `bash`/`zsh`/`fish` shell completions.
- **No Windows Boot Required** — `goodix521d-setup --windows /mnt/win` decrypts the DPAPI-sealed TLS PSK directly from a mounted Windows partition offline using `impacket`. No Windows partition at all? See [Option C (experimental Docker KVM)](#option-c-linux-only-machine-no-windows-partition--experimental-docker-kvm).
- **Generic OTP Fallback & DAC Override** — Works even when `goodix.dat` lacks an `NLM1` OTP block (`DAC = 0xc0` default, overridable via `/etc/goodix-521d/dac` or `GOODIX_521D_DAC`).
- **Prebuilt Multi-Distro Packaging** — One-command Arch `.pkg.tar.zst`, Debian/Ubuntu `.deb`, Fedora RPM/COPR spec, and OpenCV 4 & 5 support.

---

## Compatibility

| Property | Value |
|---|---|
| USB ID | `27c6:521d` (Goodix GF5298) |
| Tested hardware | ASUS ROG Zephyrus G14 (`GA401`) |
| Supported firmware | `GFUSB_GM168SEC_APP_10019` (other firmware versions are refused for safety) |
| Upstream `libfprint` | `v1.94.10` (`PRINT_VERSION = 2`, `ENROLL_STAGES = 32`) |
| OpenCV support | OpenCV 4 (`>= 4.4`) and OpenCV 5 |

Have this sensor working on another laptop model or custom DAC? Open a [Hardware Compatibility Report](https://github.com/lyzstrik/goodix-521d-sigfm/issues/new?template=hardware_report.yml)!

---

## Benchmarks

Offline evaluation using [`tools/harness.cpp`](tools/harness.cpp) on real 64×80 12-bit captures (`MATCH_THRESHOLD = 15`):

| Metric | Before (SIGFM v1) | After (SIGFM v2) |
|---|---|---|
| `ds_mid` leave-one-out genuine recall (12 presses) | `0 / 12` (max score `3`) | **`12 / 12` (100 %)**, median `1000` |
| `ds_gen` leave-one-out genuine recall (15 presses) | `0 / 15` (max score `1`) | **`13 / 15` (86.7 %)**, median `78` |
| Cross-session genuine recall (`ds_gen` → `ds_mid`) | — | **`11 / 12` (91.7 %)** |
| Impostor false accepts (56 cross-finger probes) | `0 / 56` | **`0 / 56` (max score `0`)** |
| CPU cost (`prepare` / `extract` / `score`) | — | `0.52 ms` / `2.4 ms` / `0.06–0.16 ms` |

---

## Installation

### Arch Linux (Prebuilt Package / `PKGBUILD`)

#### Option 1: One-command prebuilt install (recommended)

Downloads and installs the prebuilt `.pkg.tar.zst` from [GitHub Releases](https://github.com/lyzstrik/goodix-521d-sigfm/releases/latest) (replaces stock `libfprint` cleanly in `/usr/lib/`):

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

Both methods install `libfprint-2.so` into `/usr/lib/`, `goodix521d-enroll` and `goodix521d-setup` into `/usr/bin/`, shell completions for `bash`/`zsh`/`fish`, and helper scripts under `/usr/lib/goodix521d/`. See [`packaging/arch/README.md`](packaging/arch/README.md) for AUR notes and migrating off a manual `/usr/local/lib` install.

### Debian / Ubuntu / Pop!_OS (`.deb`)

Download the prebuilt `.deb` from [GitHub Releases](https://github.com/lyzstrik/goodix-521d-sigfm/releases/latest) and install with `apt`:

```sh
URL=$(curl -s https://api.github.com/repos/lyzstrik/goodix-521d-sigfm/releases/latest \
  | grep -o 'https://[^"]*\.deb' | head -n1)
curl -Lo /tmp/libfprint-goodix521d.deb "$URL"
sudo apt install /tmp/libfprint-goodix521d.deb
```

Or build the `.deb` locally with [`packaging/debian/build-deb.sh`](packaging/debian/build-deb.sh) (see [`packaging/debian/README.md`](packaging/debian/README.md)):

```sh
sudo apt install git meson ninja-build gcc g++ pkg-config \
  libglib2.0-dev libgusb-dev libgudev-1.0-dev libpixman-1-dev libssl-dev \
  libopencv-features2d-dev libopencv-imgproc-dev libopencv-core-dev \
  libdbus-1-dev dpkg-dev fakeroot cargo
bash packaging/debian/build-deb.sh --build
sudo apt install ./packaging/debian/libfprint-goodix521d_1.94.10-1_amd64.deb
```

The `.deb` places `libfprint-2.so` in `/usr/local/lib/` with `/etc/ld.so.conf.d/goodix-521d.conf` and a `fprintd.service` drop-in so distro `libfprint-2-2` apt dependencies stay intact.

### Fedora / RPM (COPR / `rpmbuild`)

Build from [`packaging/rpm/libfprint-goodix521d.spec`](packaging/rpm/libfprint-goodix521d.spec) (see [`packaging/rpm/README.md`](packaging/rpm/README.md)):

```sh
sudo dnf install rpm-build rpmdevtools spectool dnf-plugins-core
rpmdev-setuptree
sudo dnf builddep packaging/rpm/libfprint-goodix521d.spec
spectool -g -C ~/rpmbuild/SOURCES packaging/rpm/libfprint-goodix521d.spec
cp packaging/rpm/libfprint-goodix521d.spec ~/rpmbuild/SPECS/
rpmbuild -ba ~/rpmbuild/SPECS/libfprint-goodix521d.spec
sudo dnf install --allowerasing ~/rpmbuild/RPMS/x86_64/libfprint-goodix521d-1.94.10-1.*.x86_64.rpm
```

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

Each `27c6:521d` sensor holds a unique random TLS Pre-Shared Key (PSK) sealed with Windows DPAPI. You only need to extract it once per machine.

#### Option A: Linux-only offline recovery (recommended for dual-boot)

With your Windows partition mounted (e.g. at `/mnt/win`), `goodix521d-setup` reads the DPAPI blob from the sensor, decrypts it offline with `impacket`, verifies its SHA-256 against the sensor's MCU hash, and installs `/etc/goodix-521d/psk` (plus `otp.bin` if an `NLM1` block exists in `ProgramData/Goodix/goodix.dat`):

```sh
# Arch: sudo pacman -S python-pyusb impacket
# Debian/Ubuntu: sudo apt install python3-usb python3-impacket
sudo goodix521d-setup --windows /mnt/win
# Or from a git checkout:
sudo ./tools/goodix521d-setup --windows /mnt/win
```

#### Option B: Unseal directly on Windows

1. Dump the sealed DPAPI blob and MCU hash on Linux:
   ```sh
   sudo systemctl stop fprintd
   sudo python3 /usr/lib/goodix521d/read_sealed_key.py goodix-psk
   ```
2. Copy `goodix-psk/` plus `unseal_psk.ps1` and `run_child.cmd` (from `/usr/share/goodix521d/windows/` or `tools/windows/`) to `C:\goodix-psk` on Windows, then run in an **Administrator** PowerShell:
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
3. Shuts down the VM cleanly, mounts its raw `data.img` disk read-only via `losetup`, and decrypts + verifies `/etc/goodix-521d/psk` offline via `goodix521d-setup` + `impacket` (no PowerShell needed).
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

If no desktop Polkit authentication agent is active, run `sudo goodix521d-enroll` (auto-detects `$SUDO_USER`).

```sh
goodix521d-enroll --verify   # verify against an enrolled finger
goodix521d-enroll --replace  # replace an existing print
```

Standard `fprintd-enroll` and `fprintd-verify` work as well.

> [!TIP]
> **Coverage across all 32 stages matters most.** Each press captures a small patch of the fingertip. Deliberately follow the 6 guided zones (center, fingertip, left/right edges, lower pad, slight rotations).

### 3. PAM Integration (3-Try Password Fallback)

On Arch Linux, [`tools/setup_pam.sh`](tools/setup_pam.sh) configures `pam_fprintd.so max-tries=3 timeout=10` for `sudo`, `hyprlock`, `greetd`, and `polkit-1` while preserving password fallback and one-time `.bak` backups:

```sh
sudo /usr/lib/goodix521d/setup_pam.sh
# Or from a git checkout:
sudo ./tools/setup_pam.sh
# Restore original PAM files:
sudo /usr/lib/goodix521d/setup_pam.sh --uninstall
```

For Debian/Ubuntu (`sudo pam-auth-update`) or Fedora (`sudo authselect enable-feature with-fingerprint`), keep password fallback bounded with:

```pam
auth sufficient pam_fprintd.so max-tries=3 timeout=10
```

After 3 failed fingerprint tries, a 10 s timeout, or if the sensor is disconnected, PAM automatically falls back to your password.

---

## How It Works

- **TLS-PSK link:** The sensor acts as the TLS 1.2 client (`PSK-AES128-CBC-SHA256`). The driver verifies `/etc/goodix-521d/psk` against the sensor's SHA-256 hash, completes the handshake over OpenSSL memory BIOs, uploads the MCU config table, and reads 64×80 12-bit raw frames.
- **No resets:** Stale packets from interrupted sessions are drained and retried instead of resetting the MCU.
- **SIGFM v2 pipeline (`driver/sigfm.cpp`):**
  1. Interquartile trimmed mean across enrollment frames forms the flat-field background (halving 1-px FPN spikes).
  2. Crops the sensor's 1-px dead guard border (`62×78`), applies Gaussian low-pass (`σ=0.40`) + high-pass (`σ=5.0`) filtering and local RMS contrast normalization (`σ=8.0`).
  3. Upscales 2× for SIFT extraction + RootSIFT descriptor normalization.
  4. Bidirectional Lowe ratio (`0.84`) + scale filter + 2D Kabsch rigid geometric consensus (`MATCH_THRESHOLD = 15`).
- **Template cache & threading:** USB I/O and matching run on a `GTask` worker thread; extracted template SIFT features are cached in a thread-safe 16-entry LRU cache keyed by SHA-256 of the `GVariant` print bytes.

---

## Troubleshooting & FAQ

- **`PermissionDenied: Not Authorized: net.reactivated.fprint.device.enroll`**
  No Polkit authentication agent is active in your terminal session. Run `sudo goodix521d-enroll` (it automatically targets `$SUDO_USER` instead of `root`).
- **Sensor stops answering completely (even in Windows)**
  Shut down completely, hold the power button for 15 seconds to drain standby power from the USB MCU, then boot normally.
- **Low match rate after enrolling**
  Check that your finger is covering different angles/edges across all 32 stages (`goodix521d-enroll` guides all 6 zones). If your unit's optimal capture brightness differs from `0xc0`, try `sudo goodix521d-setup --dac 0xb8` or `0xc8`, restart `fprintd`, and re-enroll.
- **Upgrading from manual `/usr/local/lib` install to the Arch package**
  Remove the manual files so `fprintd` loads `/usr/lib/libfprint-2.so.2`:
  ```sh
  sudo rm -f /usr/local/lib/libfprint-2.so* /usr/local/bin/goodix521d-enroll \
    /etc/ld.so.conf.d/goodix-521d.conf /etc/systemd/system/fprintd.service.d/override.conf
  sudo ldconfig && sudo systemctl daemon-reload && sudo systemctl restart fprintd
  ```
- **Can this sensor unlock LUKS full-disk encryption at boot?**
  Not securely. Because `27c6:521d` performs matching on the host CPU (no Match-on-Chip) and `/boot` (initramfs) is unencrypted, putting matching + a keyfile in initramfs would defeat disk encryption. Use TPM2 (`systemd-cryptenroll --tpm2-device=auto`) or a FIDO2 biometric key for LUKS, and this driver for login/lock/sudo.

---

## Project Layout

| Path | Purpose |
|---|---|
| [`driver/`](driver/) | `libfprint` driver (`goodix521d.c`), MCU/DAC config (`goodix521d_config.{c,h}`), SIGFM v2 matcher (`sigfm.{cpp,h}`) |
| [`enroll-tui/`](enroll-tui/) | Zero-crate minimalist Rust TUI (`goodix521d-enroll`) + `bash`/`zsh`/`fish` completions |
| [`tools/`](tools/) | `goodix521d-setup`, offline Linux PSK recovery, disposable Docker Windows provisioning (`provision_psk_docker.sh`), OTP & PAM helpers, offline `harness.cpp`, Windows unseal scripts |
| [`packaging/arch/`](packaging/arch/) | Arch Linux `PKGBUILD`, `.install` hooks, and packaging guide |
| [`packaging/debian/`](packaging/debian/) | Debian/Ubuntu `.deb` builder (`build-deb.sh`) |
| [`packaging/rpm/`](packaging/rpm/) | Fedora/COPR RPM spec (`libfprint-goodix521d.spec`) and guide |
| [`.github/workflows/`](.github/workflows/) | CI (`ci.yml`) and multi-distro Release pipeline (`release.yml`) |
| [`libfprint-v1.94.10.patch`](libfprint-v1.94.10.patch) | Registers `goodix521d` and minimal OpenCV 4/5 + OpenSSL deps in `libfprint` `v1.94.10` |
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

If installed via a distro package, uninstall `libfprint-goodix521d` / `libfprint-goodix521d-git` with your package manager (and reinstall stock `libfprint` on Arch/Fedora if needed).

---

## Credits

- [t0mka14/goodix-521d-sigfm](https://github.com/t0mka14/goodix-521d-sigfm): original `goodix521d` `libfprint` driver this fork builds on.
- [goodix-fp-linux-dev/goodix-fp-dump](https://github.com/goodix-fp-linux-dev/goodix-fp-dump): USB protocol and image format.
- [goodix-fp-linux-dev/sigfm](https://github.com/goodix-fp-linux-dev/sigfm): SIGFM matching algorithm (MIT).
- [jitendradara12/goodix-5e0a](https://github.com/jitendradara12/goodix-5e0a) and [write-up](https://jitendra.is-a.dev/writings/goodix-blog/): unsealing the Windows DPAPI-sealed PSK.
- [neodyme: fingerprint reversing](https://neodyme.io/en/blog/fingerprint_reversing/)
- [libfprint](https://gitlab.freedesktop.org/libfprint/libfprint)

## License

LGPL-2.1-or-later, like `libfprint` (see [`LICENSE`](LICENSE)).
