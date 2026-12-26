"""Checks a preview frame directory: first frame is not blank and frames move."""

import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import pngutil  # noqa: E402

MIN_FRAME_DIFFERENCE = 0.5


def main() -> int:
    directory = pathlib.Path(sys.argv[1])
    frames = sorted(directory.glob("frame-*.png"))
    if len(frames) < 2:
        print(f"FAIL expected at least two frames in {directory}", file=sys.stderr)
        return 1

    first = frames[0]
    colours = pngutil.distinct_colours(first)
    if len(colours) < 8:
        print(f"FAIL {first.name} is uniform", file=sys.stderr)
        return 1

    difference = pngutil.mean_absolute_difference(frames[0], frames[-1])
    print(f"frames={len(frames)} distinct={len(colours)} diff={difference:.2f}")
    if difference <= MIN_FRAME_DIFFERENCE:
        print(f"FAIL frames do not move (diff {difference:.2f})", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
