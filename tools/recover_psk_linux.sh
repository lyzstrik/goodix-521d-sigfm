#!/bin/sh
# Recover the Goodix 521d TLS PSK offline from a mounted Windows partition,
# doing on Linux what tools/windows/unseal_psk.ps1 does on Windows.
#
#   sudo pacman -S impacket
#   sudo ./tools/recover_psk_linux.sh /mnt/win [psk_dir]
#
# Reads (read-only) the Windows SYSTEM/SECURITY registry hives to get the
# DPAPI_SYSTEM secret, decrypts the service-account master key that sealed the
# blob, then decrypts <psk_dir>/dpapi_blob.bin (default: goodix-psk/). The
# result is written to <psk_dir>/goodix.psk ONLY if its SHA-256 matches
# <psk_dir>/mcu_hash.txt, so a wrong key can never be installed.
set -eu

WIN=${1:?usage: recover_psk_linux.sh /mnt/win [psk_dir]}
HERE=$(cd "$(dirname "$0")/.." && pwd)
PSKDIR=${2:-$HERE/goodix-psk}
BLOB=$PSKDIR/dpapi_blob.bin
HASH_FILE=$PSKDIR/mcu_hash.txt

[ -f "$BLOB" ] || { echo "DPAPI blob not found: $BLOB" >&2; exit 1; }
[ -f "$HASH_FILE" ] || { echo "MCU hash not found: $HASH_FILE" >&2; exit 1; }
HASH=$(tr -d ' \r\n' < "$HASH_FILE")
python3 -c 'import impacket' 2>/dev/null \
    || { echo "impacket not found (sudo pacman -S impacket)" >&2; exit 1; }

# Extract the master key GUID dynamically from the DPAPI blob header.
GUID=$(BLOB="$BLOB" python3 - <<'PY'
import os, uuid
from impacket.dpapi import DPAPI_BLOB

with open(os.environ['BLOB'], 'rb') as f:
    blob = DPAPI_BLOB(f.read())
print(uuid.UUID(bytes_le=blob['GuidMasterKey']))
PY
)
[ -n "$GUID" ] || { echo "could not extract master key GUID from $BLOB" >&2; exit 1; }
SYSTEM=$WIN/Windows/System32/config/SYSTEM
SECURITY=$WIN/Windows/System32/config/SECURITY
[ -f "$SYSTEM" ] && [ -f "$SECURITY" ] || { echo "registry hives not found under $WIN" >&2; exit 1; }

# The blob was sealed as LOCAL SERVICE or SYSTEM, so the master key file lives
# in one of the service-account Protect dirs. Find the one named by the GUID.
MKFILE=$(find \
    "$WIN/Windows/System32/Microsoft/Protect" \
    "$WIN/Windows/ServiceProfiles/LocalService/AppData/Roaming/Microsoft/Protect" \
    "$WIN/Windows/ServiceProfiles/NetworkService/AppData/Roaming/Microsoft/Protect" \
    "$WIN/Windows/System32/config/systemprofile/AppData/Roaming/Microsoft/Protect" \
    -iname "$GUID" 2>/dev/null | head -1) \
    || true
[ -n "${MKFILE:-}" ] || { echo "master key file $GUID not found in any service profile" >&2; exit 1; }
echo "[*] master key: $MKFILE"

# impacket opens the hives read-write, so copy them off the read-only mount.
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
cp "$SYSTEM" "$TMP/SYSTEM"; cp "$SECURITY" "$TMP/SECURITY"

# Decrypt the masterkey with DPAPI_SYSTEM (UserKey), then the blob, in-process:
# dpapi.py's `unprotect` assumes the blob is a Windows CREDENTIAL, but ours is a
# raw 32-byte PSK, so use the library directly and verify against the sensor hash.
MKFILE="$MKFILE" SYSTEM="$TMP/SYSTEM" SECURITY="$TMP/SECURITY" BLOB="$BLOB" \
HASH="$HASH" OUT="$PSKDIR/goodix.psk" python3 - <<'PY'
import os, sys, hashlib
from impacket.dpapi import MasterKeyFile, MasterKey, DPAPI_BLOB
from impacket.examples.secretsdump import LocalOperations, LSASecrets

keys = {}
def grab(_t, secret):
    if secret.startswith("dpapi_machinekey:"):
        mk, uk = secret.split('\n')
        keys['machine'] = bytes.fromhex(mk.split(':')[1][2:])
        keys['user']    = bytes.fromhex(uk.split(':')[1][2:])

boot = LocalOperations(os.environ['SYSTEM']).getBootKey()
LSASecrets(os.environ['SECURITY'], boot, None, isRemote=False, history=False,
           perSecretCallback=grab).dumpSecrets()
if 'user' not in keys:
    sys.exit("could not read DPAPI_SYSTEM from the hives")

data = open(os.environ['MKFILE'], 'rb').read()
mkf = MasterKeyFile(data); data = data[len(mkf):]
mk = MasterKey(data[:mkf['MasterKeyLen']])
dk = mk.decrypt(keys['user']) or mk.decrypt(keys['machine'])
if not dk:
    sys.exit("masterkey decrypt failed with both DPAPI_SYSTEM keys")

plain = DPAPI_BLOB(open(os.environ['BLOB'], 'rb').read()).decrypt(dk)  # no entropy
if not plain:
    sys.exit("blob decrypt failed")
got = hashlib.sha256(plain).hexdigest()
if got != os.environ['HASH']:
    sys.exit(f"decrypted a key but its hash does not match the sensor\n  got  {got}\n  want {os.environ['HASH']}")
open(os.environ['OUT'], 'w').write(plain.hex() + '\n')
print(f"[+] OK, hash matches -> {os.environ['OUT']}")
PY
