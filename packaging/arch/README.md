# Publishing `libfprint-goodix521d-git` to the AUR

## 1. Push repository & update URLs

1. Push the cleaned `goodix-521d-sigfm` repository to GitHub.
2. In `packaging/arch/PKGBUILD`, set:
   - `# Maintainer: ...`
   - `url='https://github.com/lyzstrik/goodix-521d-sigfm'`
   - `source=(... 'goodix521d::git+https://github.com/lyzstrik/goodix-521d-sigfm.git')`

## 2. Test locally before publishing

### Option A: Test from your local git checkout (before pushing)

Copy the `packaging/arch/` files to a scratch build directory and point the `goodix521d` source entry at your local git repo:

```sh
mkdir -p /tmp/goodix521d-aur-test
cp packaging/arch/PKGBUILD packaging/arch/libfprint-goodix521d.install /tmp/goodix521d-aur-test/
cd /tmp/goodix521d-aur-test
sed -i "s|https://github.com/lyzstrik/goodix-521d-sigfm.git|file://$OLDPWD|" PKGBUILD
makepkg -si
namcap PKGBUILD *.pkg.tar.zst
```

*(Note: `makepkg` clones committed HEAD from `file://...`, so commit any local driver/TUI changes first.)*

### Option B: Test after pushing to GitHub

```sh
mkdir -p /tmp/goodix521d-aur-test
cp packaging/arch/PKGBUILD packaging/arch/libfprint-goodix521d.install /tmp/goodix521d-aur-test/
cd /tmp/goodix521d-aur-test
makepkg -si
namcap PKGBUILD *.pkg.tar.zst
```

## 3. Generate `.SRCINFO`

From a clean copy containing the final GitHub URL (not a `file://` test URL):

```sh
makepkg --printsrcinfo > .SRCINFO
```

## 4. Push to `aur.archlinux.org`

```sh
git clone ssh://aur@aur.archlinux.org/libfprint-goodix521d-git.git /tmp/aur-pkg
cp packaging/arch/PKGBUILD packaging/arch/libfprint-goodix521d.install /tmp/aur-pkg/
cd /tmp/aur-pkg
makepkg --printsrcinfo > .SRCINFO
git add PKGBUILD libfprint-goodix521d.install .SRCINFO
git commit -m "Initial import: libfprint-goodix521d-git"
git push
```

## 5. Migrating from a manual `/usr/local/lib` install

Because the AUR package installs `libfprint-2.so` directly into `/usr/lib/` (replacing official `libfprint`), clean up any earlier manual `install.sh` remnants before or right after `makepkg -si`:

```sh
sudo rm -f /usr/local/lib/libfprint-2.so*
sudo rm -f /etc/ld.so.conf.d/goodix-521d.conf
sudo rm -f /etc/systemd/system/fprintd.service.d/override.conf
sudo ldconfig
sudo systemctl daemon-reload
sudo systemctl restart fprintd
```

Your existing `/etc/goodix-521d/psk` and `/etc/goodix-521d/otp.bin` remain untouched and continue to work.
