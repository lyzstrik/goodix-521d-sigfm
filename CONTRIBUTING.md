# Contributing

Contributions, hardware compatibility reports, and DAC/SIGFM calibration feedback are welcome.

## Safety First

- **Never** send an MCU soft reset to `27c6:521d` (`GF5298`). A soft reset can leave the sensor unresponsive across Linux and Windows until a full power-off (hold power button for 15 s).
- **Never** commit personal sensor keys (`*.psk`, `*.bin`, `mcu_hash.txt`, `goodix-psk/`) or captured fingerprint images (`*.pgm`, `*.npy`).

## Development Workflow

### Driver & Offline SIGFM Scorer

```sh
./build.sh
# Build offline SIGFM benchmark harness (adjust opencv4/opencv5 for your distro)
g++ -O2 tools/harness.cpp driver/sigfm.cpp $(pkg-config --cflags --libs opencv4) -o harness
./harness --loo frame0.pgm frame1.pgm ...
```

When changing `driver/sigfm.cpp`:
- Always verify **0 false accepts** across impostor datasets before raising recall.
- If stored template normalization changes, bump `PRINT_VERSION` in `driver/goodix521d.c`.

### Rust TUI (`enroll-tui/`)

`enroll-tui` intentionally keeps **zero external crates** (links only system `libdbus-1` and `libc`) so it compiles offline in < 1 s across Arch, Fedora, Debian, and CI.

```sh
cargo fmt --manifest-path enroll-tui/Cargo.toml -- --check
cargo clippy --manifest-path enroll-tui/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path enroll-tui/Cargo.toml
cargo build --release --manifest-path enroll-tui/Cargo.toml
```

### Shell & Packaging Checks

```sh
sh -n build.sh install.sh tools/goodix521d-setup tools/recover_psk_linux.sh tools/setup_pam.sh
bash -n tools/provision_psk_docker.sh packaging/arch/PKGBUILD packaging/arch/libfprint-goodix521d.install packaging/debian/build-deb.sh
shellcheck -S error build.sh install.sh tools/goodix521d-setup tools/recover_psk_linux.sh tools/provision_psk_docker.sh tools/setup_pam.sh packaging/debian/build-deb.sh
```

## Submitting a Pull Request

1. Keep changes focused and verify CI passes (`Driver & Offline Scorer`, `Rust Enrollment TUI`, `Shell & Packaging Lint`).
2. For new laptop models or DAC calibrations, open a **Hardware Compatibility Report** issue so we can add your device to the README table.
