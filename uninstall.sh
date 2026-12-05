#!/bin/sh
# Uninstall the source-installed goodix521d libfprint driver, TUI, and completions.
#
#   sudo ./uninstall.sh           # removes binaries/libs/completions, keeps /etc/goodix-521d keys
#   sudo ./uninstall.sh --purge   # also removes /etc/goodix-521d and restores PAM backups
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
PURGE=0

usage() {
    cat <<'EOF'
Usage:
  sudo ./uninstall.sh [--purge]

Options:
  --purge     Also delete /etc/goodix-521d (TLS PSK, OTP, DAC) and restore PAM
              backups via tools/setup_pam.sh --uninstall.
  -h, --help  Show this help message.

By default, /etc/goodix-521d is preserved so you can reinstall or migrate to a
distro package without re-extracting your sensor's TLS PSK.
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --purge) PURGE=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown option: $1" >&2; usage >&2; exit 2 ;;
    esac
done

[ "$(id -u)" = 0 ] || { echo "run as root: sudo $0" >&2; exit 1; }

if command -v systemctl >/dev/null 2>&1; then
    systemctl stop fprintd 2>/dev/null || true
fi

if [ -d "$HERE/libfprint/build" ] && command -v ninja >/dev/null 2>&1; then
    ninja -C "$HERE/libfprint/build" uninstall >/dev/null 2>&1 || true
fi

rm -f \
    /usr/local/lib/libfprint-2.so \
    /usr/local/lib/libfprint-2.so.2 \
    /usr/local/lib/libfprint-2.so.2.0.0 \
    /usr/local/lib/pkgconfig/libfprint-2.pc \
    /usr/local/bin/goodix521d-enroll \
    /usr/local/share/bash-completion/completions/goodix521d-enroll \
    /usr/local/share/zsh/site-functions/_goodix521d-enroll \
    /usr/local/share/fish/vendor_completions.d/goodix521d-enroll.fish \
    /etc/ld.so.conf.d/goodix-521d.conf \
    /etc/systemd/system/fprintd.service.d/override.conf

rmdir /etc/systemd/system/fprintd.service.d 2>/dev/null || true
rm -rf /usr/local/include/libfprint-2

if [ "$PURGE" -eq 1 ]; then
    if [ -x "$HERE/tools/setup_pam.sh" ]; then
        "$HERE/tools/setup_pam.sh" --uninstall || true
    fi
    rm -rf /etc/goodix-521d
    echo "[*] Purged /etc/goodix-521d and restored PAM backups."
else
    echo "[*] Kept /etc/goodix-521d (use --purge to remove keys and restore PAM)."
fi

ldconfig

if command -v systemctl >/dev/null 2>&1; then
    systemctl daemon-reload 2>/dev/null || true
    systemctl start fprintd 2>/dev/null || true
fi

echo "Uninstalled goodix521d source installation cleanly."
