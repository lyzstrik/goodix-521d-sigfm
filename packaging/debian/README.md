# Building and Installing on Debian / Ubuntu (`.deb`)

This `.deb` installs `libfprint-2.so*` into `/usr/local/lib/` with `/etc/ld.so.conf.d/goodix-521d.conf` and a `fprintd` systemd `LD_LIBRARY_PATH=/usr/local/lib` override, avoiding conflicts with distribution `libfprint-2-2` apt dependencies across Ubuntu 22.04/24.04 and Debian 12/13.

## 1. Install build dependencies

```sh
sudo apt install git meson ninja-build gcc g++ pkg-config cargo dpkg \
  libglib2.0-dev libgusb-dev libgudev-1.0-dev libpixman-1-dev libssl-dev \
  libopencv-features2d-dev libopencv-imgproc-dev libopencv-core-dev
```

## 2. Build and package

From the repository root:

```sh
./packaging/debian/build-deb.sh --build
```

If `./libfprint/build` and `./enroll-tui/target/release/goodix521d-enroll` are already built, omit `--build`:

```sh
./packaging/debian/build-deb.sh
```

## 3. Install and provision

```sh
sudo apt install ./packaging/debian/libfprint-goodix521d_1.94.10-1_amd64.deb
sudo goodix521d-setup --windows /mnt/win
sudo systemctl restart fprintd
goodix521d-enroll
sudo pam-auth-update
```
