#!/bin/sh
# Configure pam_fprintd.so for sudo, hyprlock, greetd, and polkit-1 on Arch Linux.
# Uses `sufficient` with max-tries=3 timeout=10: after 3 failed fingerprint
# attempts (or a 10s timeout / missing sensor), PAM falls through to
# system-auth (pam_unix.so + pam_faillock.so, 3 password attempts by default).
# Saves one-time .bak backups before modifying existing files.
#
#   sudo ./tools/setup_pam.sh
#   sudo ./tools/setup_pam.sh --uninstall
set -eu

[ "$(id -u)" = 0 ] || { echo "run as root: sudo $0" >&2; exit 1; }

if [ "${1:-}" = "--uninstall" ]; then
    for svc in sudo hyprlock greetd; do
        if [ -f "/etc/pam.d/$svc.bak" ]; then
            mv "/etc/pam.d/$svc.bak" "/etc/pam.d/$svc"
            echo "Restored /etc/pam.d/$svc"
        fi
    done
    if [ -f /etc/pam.d/polkit-1 ]; then
        rm -f /etc/pam.d/polkit-1
        echo "Removed /etc/pam.d/polkit-1"
    fi
    exit 0
fi

[ -z "${1:-}" ] || { echo "usage: sudo $0 [--uninstall]" >&2; exit 2; }
[ -f /usr/lib/security/pam_fprintd.so ] || {
    echo "missing /usr/lib/security/pam_fprintd.so (install fprintd first)" >&2
    exit 1
}

backup_once() {
    if [ -f "$1" ] && [ ! -f "$1.bak" ]; then
        cp -a "$1" "$1.bak"
    fi
}

write_pam() {
    target=$1
    tmp=$(mktemp "${target}.tmp.XXXXXX")
    cat > "$tmp"
    chmod 644 "$tmp"
    chown root:root "$tmp"
    mv "$tmp" "$target"
    echo "Updated $target"
}

if [ -f /etc/pam.d/sudo ]; then
    backup_once /etc/pam.d/sudo
    write_pam /etc/pam.d/sudo <<'EOF'
#%PAM-1.0

auth       sufficient   pam_fprintd.so max-tries=3 timeout=10
auth       include      system-auth
account    include      system-auth
session    include      system-auth
session    optional     pam_systemd.so class=none
EOF
fi

if [ -f /etc/pam.d/hyprlock ]; then
    backup_once /etc/pam.d/hyprlock
    write_pam /etc/pam.d/hyprlock <<'EOF'
# PAM configuration file for hyprlock
# the 'login' configuration file (see /etc/pam.d/login)

auth        sufficient  pam_fprintd.so max-tries=3 timeout=10
auth        include     login
EOF
fi

if [ -f /etc/pam.d/greetd ]; then
    backup_once /etc/pam.d/greetd
    write_pam /etc/pam.d/greetd <<'EOF'
#%PAM-1.0

auth       required     pam_securetty.so
auth       requisite    pam_nologin.so
auth       sufficient   pam_fprintd.so max-tries=3 timeout=10
auth       include      system-local-login
account    include      system-local-login
session    include      system-local-login
EOF
fi

write_pam /etc/pam.d/polkit-1 <<'EOF'
#%PAM-1.0

auth       sufficient   pam_fprintd.so max-tries=3 timeout=10
auth       include      system-auth
account    include      system-auth
password   include      system-auth
session    include      system-auth
EOF

cat <<'EOF'

PAM fingerprint auth is configured with max-tries=3 timeout=10.
After 3 failed fingerprint attempts (or a 10s timeout / missing sensor),
PAM falls through to system-auth (pam_unix.so + pam_faillock.so, 3 password
attempts by default on Arch).
EOF
