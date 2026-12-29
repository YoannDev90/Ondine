"""Checks a scene that never names its strands in a rule leaves them still.

The preview sweeps every channel while it renders, so identical frames can only
mean the shader folds those channels away instead of reading them.
"""

import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
ONDINE = ROOT / "target" / "debug" / "ondine"

sys.path.insert(0, str(ROOT / "tests"))
import pngutil  # noqa: E402

SCENE = """
scene "still" {
  background: #05070d
  palette: [ #eafff8, #28d69b, #16233d ]
  center: (0.5, 0.5)

  strands 16 as s {
    radius: -0.3 + i * 0.04
    sweep:  1.6
    reach:  0.5
    width:  0.006
    color:  palette[clamp(i / 15, 0, 1)]
    dot:    1
  }
}
"""


def main() -> int:
    with tempfile.TemporaryDirectory() as work:
        scene = pathlib.Path(work) / "still.ond"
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
                "320x180",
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

        difference = pngutil.mean_absolute_difference(rendered[0], rendered[-1])
        print(f"diff={difference:.4f}")
        if difference != 0.0:
            print(f"FAIL the strands moved (diff {difference:.4f})", file=sys.stderr)
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
