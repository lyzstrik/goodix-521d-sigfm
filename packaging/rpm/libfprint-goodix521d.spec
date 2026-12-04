%global libfprint_ver 1.94.10
%global _vpath_srcdir libfprint-v%{libfprint_ver}
%global _vpath_builddir libfprint-build

Name:           libfprint-goodix521d
Version:        1.94.10
Release:        1%{?dist}
Summary:        Fingerprint reader library with Goodix 27c6:521d SIGFM driver and enrollment TUI

License:        LGPL-2.1-or-later
URL:            https://github.com/lyzstrik/goodix-521d-sigfm
Source0:        https://gitlab.freedesktop.org/libfprint/libfprint/-/archive/v%{libfprint_ver}/libfprint-v%{libfprint_ver}.tar.bz2
Source1:        %{url}/archive/refs/heads/main.tar.gz#/goodix-521d-sigfm-%{version}.tar.gz

ExclusiveArch:  x86_64

BuildRequires:  meson
BuildRequires:  ninja-build
BuildRequires:  gcc
BuildRequires:  gcc-c++
BuildRequires:  git
BuildRequires:  cargo
BuildRequires:  pkgconfig(glib-2.0)
BuildRequires:  pkgconfig(gusb)
BuildRequires:  pkgconfig(gudev-1.0)
BuildRequires:  pkgconfig(pixman-1)
BuildRequires:  pkgconfig(openssl)
BuildRequires:  pkgconfig(dbus-1)
BuildRequires:  pkgconfig(udev)
BuildRequires:  opencv-devel
BuildRequires:  gobject-introspection-devel
BuildRequires:  systemd-devel
BuildRequires:  systemd-rpm-macros

Requires:       opencv-core
Requires:       opencv-imgproc
Requires:       opencv-features2d
Requires:       dbus-libs

Recommends:     fprintd
Recommends:     python3-pyusb
Recommends:     python3-impacket

Provides:       libfprint = %{version}-%{release}
Provides:       libfprint-devel = %{version}-%{release}
Conflicts:      libfprint
Conflicts:      libfprint-devel

%description
Patched libfprint %{libfprint_ver} with the Goodix 27c6:521d (GF5298) TLS-PSK +
SIGFM fingerprint driver, the goodix521d-enroll Rust TUI, and the
goodix521d-setup provisioning helper.

%prep
%setup -q -c -T
tar -xf %{SOURCE0}
mkdir -p goodix-src
tar -xf %{SOURCE1} -C goodix-src --strip-components=1

git -C %{_vpath_srcdir} apply "$PWD/goodix-src/libfprint-v1.94.10.patch"
mkdir -p %{_vpath_srcdir}/libfprint/drivers/goodix521d
cp -a goodix-src/driver/* %{_vpath_srcdir}/libfprint/drivers/goodix521d/

%build
%meson \
    -Ddoc=false \
    -Dinstalled-tests=false \
    -Dgtk-examples=false \
    -Dudev_hwdb=disabled
%meson_build

cargo build --release --manifest-path goodix-src/enroll-tui/Cargo.toml

%install
%meson_install

install -Dm755 goodix-src/enroll-tui/target/release/goodix521d-enroll \
    %{buildroot}%{_bindir}/goodix521d-enroll
install -Dm755 goodix-src/tools/goodix521d-setup \
    %{buildroot}%{_bindir}/goodix521d-setup

install -Dm644 goodix-src/enroll-tui/completions/goodix521d-enroll.bash \
    %{buildroot}%{_datadir}/bash-completion/completions/goodix521d-enroll
install -Dm644 goodix-src/enroll-tui/completions/_goodix521d-enroll \
    %{buildroot}%{_datadir}/zsh/site-functions/_goodix521d-enroll
install -Dm644 goodix-src/enroll-tui/completions/goodix521d-enroll.fish \
    %{buildroot}%{_datadir}/fish/vendor_completions.d/goodix521d-enroll.fish

install -Dm755 -t %{buildroot}%{_prefix}/lib/goodix521d \
    goodix-src/tools/read_sealed_key.py \
    goodix-src/tools/extract_otp.py \
    goodix-src/tools/read_otp_sensor.py \
    goodix-src/tools/recover_psk_linux.sh \
    goodix-src/tools/provision_psk_docker.sh \
    goodix-src/tools/setup_pam.sh

install -Dm644 -t %{buildroot}%{_datadir}/goodix521d/windows \
    goodix-src/tools/windows/unseal_psk.ps1 \
    goodix-src/tools/windows/run_child.cmd

%files
%license goodix-src/LICENSE
%{_libdir}/libfprint-2.so*
%{_libdir}/girepository-1.0/FPrint-2.0.typelib
%{_libdir}/pkgconfig/libfprint-2.pc
%{_includedir}/libfprint-2/
%{_datadir}/gir-1.0/FPrint-2.0.gir
%{_datadir}/metainfo/org.freedesktop.libfprint.metainfo.xml
%{_udevrulesdir}/70-libfprint-2.rules
%{_bindir}/goodix521d-enroll
%{_bindir}/goodix521d-setup
%{_datadir}/bash-completion/completions/goodix521d-enroll
%{_datadir}/zsh/site-functions/_goodix521d-enroll
%{_datadir}/fish/vendor_completions.d/goodix521d-enroll.fish
%dir %{_prefix}/lib/goodix521d
%{_prefix}/lib/goodix521d/read_sealed_key.py
%{_prefix}/lib/goodix521d/extract_otp.py
%{_prefix}/lib/goodix521d/read_otp_sensor.py
%{_prefix}/lib/goodix521d/recover_psk_linux.sh
%{_prefix}/lib/goodix521d/provision_psk_docker.sh
%{_prefix}/lib/goodix521d/setup_pam.sh
%dir %{_datadir}/goodix521d
%dir %{_datadir}/goodix521d/windows
%{_datadir}/goodix521d/windows/unseal_psk.ps1
%{_datadir}/goodix521d/windows/run_child.cmd

%changelog
* Fri Dec 04 2026 Goodix 521d Contributors - 1.94.10-1
- Initial Fedora/COPR package for libfprint-goodix521d
