"""Checks a following palette leaves the picture alone at 0.5 and slides it later.

The preview host sweeps `paletteShift` from 0.5, so frame 0 of a scene that
follows a value is the palette exactly as written: the lit pixels have to match
the same scene without `follows`, to within the rounding of a mix. A later frame
has slid the ramp, and the stars here neither blink nor move, so any difference
between those two is the palette's.

The comparison is taken on the lit pixels alone: the stars cover a few percent
of the frame, and a mean over the whole picture would drown the very thing being
measured.

`preview` drives the shader with synthetic values instead of running the VM, so
this says nothing about which value a formula produces — the VM and daemon tests
hold that. What it holds is the path from the uniform to the colours.
"""

import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
ONDINE = ROOT / "target" / "debug" / "ondine"

sys.path.insert(0, str(ROOT / "tests"))
import pngutil  # noqa: E402

BODY = """
  background: #05070d
  palette: [ #eafff8, #28d69b, #16233d, #7a2a4a ]
  center: (0.5, 0.5)

  stars as st {
    count: 2000
    size: 1.4
    brightness: 0.7
    twinkle: 0.0
    color: palette[0.15]
  }
"""

STILL = f'scene "still" {{{BODY}}}\n'
FOLLOWING = f'scene "following" {{{BODY.replace("]", "] follows cpu.load", 1)}}}\n'

LIT = 24  # steps above the background that count as a star
# The two paths are the same mix, one on the CPU and one on the GPU, so they can
# round a step or two apart; a slid ramp moves whole tens.
NEUTRAL_MEAN = 1.0
NEUTRAL_WIDEST = 3
SLID_MEAN = 5.0


def render(work: pathlib.Path, name: str, source: str, frames: int) -> list[pathlib.Path]:
    scene = work / f"{name}.ond"
    scene.write_text(source, encoding="utf-8")
    out = work / name
    subprocess.run(
        [
            str(ONDINE),
            "preview",
            str(scene),
            "--frames",
            str(frames),
            "--fps",
            "30",
            "--size",
            "480x270",
            "--out",
            str(out),
        ],
        cwd=ROOT,
        check=True,
        capture_output=True,
    )
    rendered = sorted(out.glob("frame-*.png"))
    if len(rendered) < frames:
        raise SystemExit(f"FAIL expected {frames} frames for {name}, got {len(rendered)}")
    return rendered


def lit_difference(first: pathlib.Path, second: pathlib.Path) -> tuple[float, int]:
    """Mean and widest step between two frames, over the pixels that are lit."""
    width, height, channels_a, rows_a = pngutil.decode(first)
    _width, _height, channels_b, rows_b = pngutil.decode(second)
    total = 0
    samples = 0
    widest = 0
    for y in range(height):
        row_a, row_b = rows_a[y], rows_b[y]
        for x in range(width):
            offset_a, offset_b = x * channels_a, x * channels_b
            if max(row_a[offset_a : offset_a + 3]) < LIT and max(row_b[offset_b : offset_b + 3]) < LIT:
                continue
            for channel in range(3):
                step = abs(row_a[offset_a + channel] - row_b[offset_b + channel])
                total += step
                samples += 1
                widest = max(widest, step)
    return (total / samples if samples else 0.0), widest


def main() -> int:
    with tempfile.TemporaryDirectory() as work:
        work = pathlib.Path(work)
        still = render(work, "still", STILL, 1)[0]
        following = render(work, "following", FOLLOWING, 31)

        # Frame 0 sits at the neutral point of the sweep: the ramp as written.
        mean, widest = lit_difference(still, following[0])
        print(f"neutral mean={mean:.3f} widest={widest}")
        if mean > NEUTRAL_MEAN or widest > NEUTRAL_WIDEST:
            print(
                f"FAIL 0.5 should leave the ramp as written (mean {mean:.3f}, widest {widest})",
                file=sys.stderr,
            )
            return 1

        slid, _ = lit_difference(following[0], following[-1])
        print(f"slid={slid:.3f}")
        if slid <= SLID_MEAN:
            print(f"FAIL the palette never slid (diff {slid:.3f})", file=sys.stderr)
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
