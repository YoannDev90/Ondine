"""Checks the thin-line layer draws lines and that they move.

The strands are pushed off screen so every lit pixel comes from the filaments.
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
scene "thin" {
  background: #0d1420
  palette: [ #eafff8, #28d69b, #16233d ]
  center: (0.5, 0.5)

  filaments as f {
    count: 90
    scale: 3.4
    warp: 0.22
    drift: 0.05
    width: 0.012
    opacity: 0.32
    color: palette[0.5]
    dust: 0.3
  }

  strands 2 as s {
    radius: 6.0 + i * 0.03
    sweep:  1.6
    reach:  0.2
    width:  0.003
    color:  palette[0.5]
  }
}
"""

# The lit share must be small (hair-thin lines, not a wash) but clearly there.
MIN_LIT = 0.04
MAX_LIT = 0.60
MIN_DIFFERENCE = 0.5


def green_values(path: pathlib.Path) -> list[int]:
    width, _height, channels, rows = pngutil.decode(path)
    return [row[x * channels + 1] for row in rows for x in range(0, width, 2)]


def lit_share(path: pathlib.Path) -> float:
    """Share of pixels brighter than the ground, which is the lines' ink."""
    sample = green_values(path)
    ground = statistics.median(sample)
    return sum(1 for value in sample if value > ground + 12) / len(sample)


def main() -> int:
    with tempfile.TemporaryDirectory() as work:
        scene = pathlib.Path(work) / "thin.ond"
        scene.write_text(SCENE, encoding="utf-8")
        frames = pathlib.Path(work) / "frames"
        subprocess.run(
            [
                str(ONDINE),
                "preview",
                str(scene),
                "--frames",
                "4",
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
        if len(rendered) < 4:
            print(f"FAIL expected four frames, got {len(rendered)}", file=sys.stderr)
            return 1

        share = lit_share(rendered[0])
        difference = pngutil.mean_absolute_difference(rendered[0], rendered[-1])
        print(f"lit={share:.3f} diff={difference:.2f}")
        if not MIN_LIT <= share <= MAX_LIT:
            print(f"FAIL lit share {share:.3f} is out of range", file=sys.stderr)
            return 1
        if difference <= MIN_DIFFERENCE:
            print(f"FAIL the lines do not move (diff {difference:.2f})", file=sys.stderr)
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
