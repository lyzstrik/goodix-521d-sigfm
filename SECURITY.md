# Security Policy

## Threat Model & Hardware Notes

- **Host-side matching**: The Goodix `27c6:521d` (`GF5298`) is a raw-image sensor with no Match-on-Chip. Images travel over TLS 1.2 (`PSK-AES128-CBC-SHA256`) and are matched in user space on the host CPU via SIGFM.
- **Key storage**: `/etc/goodix-521d/` is `root:root` mode `0700`, and `/etc/goodix-521d/psk` is mode `0600`. The driver verifies the PSK's SHA-256 against the hash reported by the sensor before starting TLS.
- **No LUKS disk unlock**: Because matching occurs on the host CPU and `/boot` (initramfs) is unencrypted, using this sensor to unlock LUKS at boot would defeat disk encryption security. Use TPM2 (`systemd-cryptenroll --tpm2-device=auto`) or a hardware FIDO2 biometric key for LUKS, and use this driver for session/PAM auth (`sudo`, lockscreen, login, polkit).
- **PAM fallback**: Always place `auth sufficient pam_fprintd.so max-tries=3 timeout=10` **before** password auth so sensor disconnection or injury always falls back cleanly to password authentication.
- **Sensor safety**: This driver is strictly read-only with respect to sensor firmware/keys and never issues MCU resets.

## Reporting a Vulnerability

Please report security issues (e.g., false-accept regressions in SIGFM, privilege escalation in setup scripts, or unsafe file permissions) via GitHub Security Advisories on this repository or by opening a private report to the maintainer (`lyzstrik <c.jeammot@gmail.com>`).
