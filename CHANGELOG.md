# Changelog

All notable changes to this project are documented here.

## [v0.2.0] - 2026-12-04

### Added
- Automated disposable Docker KVM Windows provisioning script (`tools/provision_psk_docker.sh`) for Linux-only machines without a Windows dual-boot.
- Prebuilt Arch Linux `.pkg.tar.zst` package published automatically on GitHub Releases alongside `.deb` and standalone `goodix521d-enroll`.
- Static English shell completions (`bash`, `zsh`, `fish`) installed automatically by `install.sh` and all distro packages.
- Community templates (`CONTRIBUTING.md`, `SECURITY.md`, GitHub issue forms) and expanded troubleshooting/FAQ documentation.

### Changed
- Redesigned `goodix521d-enroll` into a calm, minimalist monochrome Rust TUI in English (zero external crates).
- Fixed `libfprint-v1.94.10.patch` to link only the minimal OpenCV libraries (`core`, `imgproc`, `features`/`features2d`, `flann`) so `g-ir-scanner` no longer pulls optional Qt6/VTK/HDF5 modules on Arch.
- Added `glib2-devel` to Arch `PKGBUILD` `makedepends` and `options=('!debug')`.
- Updated `tools/setup_pam.sh` to enforce `max-tries=3 timeout=10` across `sudo`, `hyprlock`, `greetd`, and `polkit-1`.

## [v0.1.1] - 2026-12-04

### Added
- Automated Arch Linux `.pkg.tar.zst` release build via `archlinux:base-devel` container.

## [v0.1.0] - 2026-12-04

### Added
- **SIGFM v2 matcher** (`driver/sigfm.cpp`): interquartile background mean, 1-px dead-border crop, Gaussian band-pass + local RMS contrast, 2x SIFT + RootSIFT, bidirectional Lowe ratio + 2D Kabsch rigid consensus (`MATCH_THRESHOLD = 15`, `PRINT_VERSION = 2`).
- **Driver improvements** (`driver/goodix521d.c`, `driver/goodix521d_config.{c,h}`): 0-frame retry fix, optional `otp.bin` generic fallback (`0xc0`) with `/etc/goodix-521d/dac` and `GOODIX_521D_DAC` overrides, thread-safe 16-entry LRU template SIFT cache, snappier verify capture (~0.4 s).
- **Zero-crate Rust TUI** (`enroll-tui/`): `goodix521d-enroll` talking natively to `fprintd` over `libdbus-1`.
- **Linux setup tooling**: `tools/goodix521d-setup`, `tools/recover_psk_linux.sh` (offline DPAPI recovery via `impacket`), `tools/setup_pam.sh`, `tools/harness.cpp`.
- **Multi-distro packaging & CI**: Arch (`packaging/arch/`), Fedora RPM/COPR (`packaging/rpm/`), Debian/Ubuntu `.deb` (`packaging/debian/`), GitHub Actions CI and Release pipelines.
- OpenCV 5 compatibility in `libfprint-v1.94.10.patch`.
