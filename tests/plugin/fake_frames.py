#!/usr/bin/env python3
"""Streams protocol frames to a unix socket so the QML bridge test has input."""

import os
import socket
import struct
import sys
import time

MAGIC = 0x49444E4F
SCHEMA = 4
CHANNELS = 6
EXTRAS = 5

# A small bed and a small surface, so the bridge is exercised on the field path
# and not only on the channel path. Shapes are (nodes, stems) and (columns, rows).
FRONDS = (9, 24)
WATER = (96, 54)


def field(width: int, height: int, phase: float, spikes: bool) -> bytes:
    texels = bytearray()
    for row in range(height):
        for column in range(width):
            across = column / max(width - 1, 1)
            down = row / max(height - 1, 1)
            offset = int(127 + 60 * across * (phase - 0.5) * 2)
            speed = int(255 * down) if spikes else 0
            texels += bytes((offset, 128, speed, 255))
    return bytes(texels)


def encode(time_s: float, values, extras=(0.25, 0.5, 0.0, 0.0, 0.5)) -> bytes:
    shape = struct.pack("<HHHH", FRONDS[0], FRONDS[1], WATER[0], WATER[1])
    body = field(FRONDS[0], FRONDS[1], min(time_s, 1.0), True)
    body += field(WATER[0], WATER[1], min(time_s, 1.0), False)
    return struct.pack("<IHHd11f", MAGIC, SCHEMA, CHANNELS, time_s, *values, *extras) + shape + body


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
