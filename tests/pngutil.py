"""Minimal PNG reader for the render checks (no third-party packages)."""

import struct
import zlib


def decode(path):
    """Returns (width, height, channels, rows) for an 8-bit RGB/RGBA PNG."""
    data = open(path, "rb").read()
    if not data.startswith(b"\x89PNG\r\n\x1a\n"):
        raise ValueError(f"{path} is not a PNG")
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
    rows = []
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
                best = min((left, up, upper_left), key=lambda value: abs(value - estimate))
                line[index] = (line[index] + best) & 0xFF
            elif filter_type != 0:
                raise ValueError(f"bad PNG filter {filter_type}")
        rows.append(bytes(line))
        previous = line
    return width, height, channels, rows


def distinct_colours(path, step=4):
    width, height, channels, rows = decode(path)
    seen = set()
    for y in range(0, height, step):
        row = rows[y]
        for x in range(0, width, step):
            offset = x * channels
            seen.add(row[offset : offset + 3])
    return seen


def mean_absolute_difference(first, second):
    """Mean |a-b| over RGB samples of two same-sized PNGs, in 0..255."""
    width_a, height_a, channels_a, rows_a = decode(first)
    width_b, height_b, channels_b, rows_b = decode(second)
    if (width_a, height_a) != (width_b, height_b):
        raise ValueError("frames have different sizes")
    total = 0
    samples = 0
    for y in range(height_a):
        row_a = rows_a[y]
        row_b = rows_b[y]
        for x in range(width_a):
            offset_a = x * channels_a
            offset_b = x * channels_b
            for channel in range(3):
                total += abs(row_a[offset_a + channel] - row_b[offset_b + channel])
                samples += 1
    return total / samples
