"""Checks the star layer draws small dots that blink in place.

The strands are pushed off screen and the filaments omitted, so every lit pixel
comes from the stars and any frame-to-frame change is their blink alone.
"""

import pathlib
import statistics
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
ONDINE = ROOT / "target" / "debug" / "ondine"

sys.path.insert(0, str(ROOT / "tests"))
import pngutil  # noqa: E402

SCENE = """
scene "sky" {
  background: #05070d
  palette: [ #eafff8, #28d69b, #16233d ]
  center: (0.5, 0.5)

  stars as st {
    count: 900
    size: 0.9
    brightness: 0.5
    twinkle: 0.45
    color: palette[0]
  }

  strands 2 as s {
    radius: 6.0 + i * 0.03
    sweep:  1.6
    reach:  0.2
    width:  0.003
    color:  palette[0.5]
  }
}

on cpu.load > 0.5 { st.pulse(0.4, over: 2s) }
"""

# Sparse dots: a few percent of the frame, never a wash.
MIN_LIT = 0.003
MAX_LIT = 0.20
MIN_DIFFERENCE = 0.02


def green_values(path: pathlib.Path) -> list[int]:
    width, _height, channels, rows = pngutil.decode(path)
    return [row[x * channels + 1] for row in rows for x in range(0, width)]


def lit_share(path: pathlib.Path) -> float:
    sample = green_values(path)
    ground = statistics.median(sample)
    return sum(1 for value in sample if value > ground + 12) / len(sample)


def main() -> int:
    with tempfile.TemporaryDirectory() as work:
        scene = pathlib.Path(work) / "sky.ond"
        scene.write_text(SCENE, encoding="utf-8")
        frames = pathlib.Path(work) / "frames"
        subprocess.run(
            [
                str(ONDINE),
                "preview",
                str(scene),
                "--frames",
                "3",
                "--fps",
                "12",
                "--size",
                "480x270",
                "--out",
                str(frames),
            ],
            cwd=ROOT,
            check=True,
        )
        rendered = sorted(frames.glob("frame-*.png"))
        if len(rendered) < 3:
            print(f"FAIL expected three frames, got {len(rendered)}", file=sys.stderr)
            return 1

        share = lit_share(rendered[0])
        difference = pngutil.mean_absolute_difference(rendered[0], rendered[-1])
        print(f"lit={share:.4f} diff={difference:.3f}")
        if not MIN_LIT <= share <= MAX_LIT:
            print(f"FAIL lit share {share:.4f} is out of range", file=sys.stderr)
            return 1
        if difference <= MIN_DIFFERENCE:
            print(f"FAIL the stars do not blink (diff {difference:.3f})", file=sys.stderr)
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
