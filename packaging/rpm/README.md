# Building and Publishing on Fedora (RPM / COPR)

## 1. Local `rpmbuild`

Install build tools and spec dependencies:

```sh
sudo dnf install rpm-build rpmdevtools spectool dnf-plugins-core
rpmdev-setuptree
sudo dnf builddep packaging/rpm/libfprint-goodix521d.spec
```

Download `Source0` and package the local repository as `Source1` (or fetch `Source1` from GitHub with `spectool -g`):

```sh
spectool -g -C ~/rpmbuild/SOURCES packaging/rpm/libfprint-goodix521d.spec
# Or, to build from your local git HEAD instead of downloading Source1:
git archive --format=tar.gz --prefix=goodix-521d-sigfm-1.94.10/ HEAD \
  -o ~/rpmbuild/SOURCES/goodix-521d-sigfm-1.94.10.tar.gz

cp packaging/rpm/libfprint-goodix521d.spec ~/rpmbuild/SPECS/
rpmbuild -ba ~/rpmbuild/SPECS/libfprint-goodix521d.spec
```

Install the resulting RPM (replacing Fedora's `libfprint`):

```sh
sudo dnf install --allowerasing ~/rpmbuild/RPMS/x86_64/libfprint-goodix521d-1.94.10-1.*.x86_64.rpm
```

## 2. Publishing via Fedora COPR

1. Create a COPR project (e.g. `goodix-521d-sigfm`) targeting `fedora-40-x86_64`, `fedora-41-x86_64`, `fedora-42-x86_64`, and `fedora-rawhide-x86_64`.
2. Build an SRPM locally and upload it, or point COPR's SCM source at this GitHub repo with spec path `packaging/rpm/libfprint-goodix521d.spec` and **enable internet access during build** only if `spectool`/source fetching is used; otherwise upload the `.src.rpm`:

```sh
rpmbuild -bs ~/rpmbuild/SPECS/libfprint-goodix521d.spec
copr-cli build goodix-521d-sigfm ~/rpmbuild/SRPMS/libfprint-goodix521d-1.94.10-1.*.src.rpm
```

## 3. Post-install setup on Fedora

```sh
sudo goodix521d-setup --windows /mnt/win
sudo systemctl restart fprintd
goodix521d-enroll
sudo authselect enable-feature with-fingerprint
```
