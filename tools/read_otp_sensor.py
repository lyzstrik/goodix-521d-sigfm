#!/usr/bin/env python3
"""Read the factory OTP calibration straight from the Goodix 27c6:521d.

    sudo systemctl stop fprintd
    sudo python3 tools/read_otp_sensor.py otp.bin

The Windows goodix.dat on some driver versions does not cache the raw OTP, so
read it from the sensor instead (command 0xa6, like goodix-fp-dump). Read-only.
The driver needs a 64-byte block starting with the marker "NLM1".
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from read_sealed_key import Sensor  # reuse the exact same USB protocol

CMD_READ_OTP = 0xa6
OTP_LEN = 64


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    s = Sensor()
    s.nop()
    print('firmware', s.firmware())
    otp = s.command(CMD_READ_OTP, b'\x00\x00')
    print(f'sensor returned {len(otp)} bytes, starts with {otp[:4]!r}')
    if len(otp) < OTP_LEN:
        sys.exit(f'OTP too short ({len(otp)} < {OTP_LEN})')
    otp = otp[:OTP_LEN]
    if otp[:4] != b'NLM1':
        # Not fatal to save, but the driver will reject anything but NLM1.
        print('warning: OTP does not start with NLM1; the driver will reject it',
              file=sys.stderr)
    fd = os.open(sys.argv[1], os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, 'wb') as f:
        f.write(otp)
    print(f'wrote {sys.argv[1]} ({OTP_LEN} bytes): {otp.hex()}')


if __name__ == '__main__':
    main()
