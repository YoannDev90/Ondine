#!/usr/bin/env python3
"""Streams protocol frames to a unix socket so the QML bridge test has input."""

import os
import socket
import struct
import sys
import time

MAGIC = 0x49444E4F
SCHEMA = 2
CHANNELS = 6
EXTRAS = 4


def encode(time_s: float, values, extras=(0.25, 0.5, 0.0, 0.0)) -> bytes:
    return struct.pack("<IHHd10f", MAGIC, SCHEMA, CHANNELS, time_s, *values, *extras)


def main() -> int:
    path = sys.argv[1]
    if os.path.exists(path):
        os.unlink(path)
    server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    server.bind(path)
    server.listen(1)
    server.settimeout(30.0)
    try:
        client, _ = server.accept()
    except socket.timeout:
        return 1
    start = time.monotonic()
    try:
        while True:
            elapsed = time.monotonic() - start
            energy = min(1.0, elapsed / 1.0)
            frame = encode(elapsed, [energy, 0.0, 0.0, 0.0, 0.0, 0.0])
            client.sendall(frame)
            time.sleep(0.02)
    except (BrokenPipeError, ConnectionResetError):
        return 0
    finally:
        client.close()
        server.close()
        if os.path.exists(path):
            os.unlink(path)


if __name__ == "__main__":
    sys.exit(main())
