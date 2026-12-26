"""Checks a rendered wallpaper grab: not uniform, not black."""

import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import pngutil  # noqa: E402


def main() -> int:
    path = sys.argv[1]
    colours = pngutil.distinct_colours(path)
    width, height, channels, rows = pngutil.decode(path)
    total = 0
    samples = 0
    for y in range(0, height, 4):
        row = rows[y]
        for x in range(0, width, 4):
            offset = x * channels
            total += sum(row[offset : offset + 3])
            samples += 3
    average = total / samples if samples else 0.0

    print(f"image {width}x{height} distinct={len(colours)} mean={average:.1f}")
    if len(colours) < 8:
        print("FAIL uniform image", file=sys.stderr)
        return 1
    if average < 2.0:
        print("FAIL image is black", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
