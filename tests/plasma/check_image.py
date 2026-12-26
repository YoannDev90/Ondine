"""Reads a PNG grab and checks the wallpaper actually drew something."""

import struct
import sys
import zlib


def decode(path):
    data = open(path, "rb").read()
    if not data.startswith(b"\x89PNG\r\n\x1a\n"):
        raise ValueError("not a PNG")
    pos = 8
    width = height = depth = color_type = None
    idat = b""
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos : pos + 4])
        kind = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if kind == b"IHDR":
            width, height, depth, color_type, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
            if depth != 8 or interlace != 0 or color_type not in (2, 6):
                raise ValueError(f"unsupported PNG: depth={depth} type={color_type}")
        elif kind == b"IDAT":
            idat += chunk
        elif kind == b"IEND":
            break
    channels = 4 if color_type == 6 else 3
    raw = zlib.decompress(idat)
    stride = width * channels
    pixels = []
    previous = bytearray(stride)
    offset = 0
    for _ in range(height):
        filter_type = raw[offset]
        offset += 1
        line = bytearray(raw[offset : offset + stride])
        offset += stride
        for index in range(stride):
            left = line[index - channels] if index >= channels else 0
            up = previous[index]
            upper_left = previous[index - channels] if index >= channels else 0
            if filter_type == 1:
                line[index] = (line[index] + left) & 0xFF
            elif filter_type == 2:
                line[index] = (line[index] + up) & 0xFF
            elif filter_type == 3:
                line[index] = (line[index] + (left + up) // 2) & 0xFF
            elif filter_type == 4:
                estimate = left + up - upper_left
                candidates = (left, up, upper_left)
                best = min(candidates, key=lambda value: abs(value - estimate))
                line[index] = (line[index] + best) & 0xFF
            elif filter_type != 0:
                raise ValueError(f"bad filter {filter_type}")
        pixels.append(bytes(line))
        previous = line
    return width, height, channels, pixels


def main() -> int:
    path = sys.argv[1]
    width, height, channels, rows = decode(path)

    distinct = set()
    total = 0
    for y in range(0, height, 4):
        row = rows[y]
        for x in range(0, width, 4):
            offset = x * channels
            pixel = row[offset : offset + 3]
            distinct.add(pixel)
            total += sum(pixel)
    average = total / (3 * len(distinct)) if distinct else 0.0

    print(f"image {width}x{height} distinct={len(distinct)} mean={average:.1f}")
    if len(distinct) < 8:
        print("FAIL uniform image", file=sys.stderr)
        return 1
    if average < 2.0:
        print("FAIL image is black", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
