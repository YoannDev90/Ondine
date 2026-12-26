"""Builds the example scene into a cached fixture directory."""

import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
CACHE = ROOT / "tests" / "plasma" / ".fixture"
SCENE = ROOT / "examples" / "swirl.ond"


def ensure() -> pathlib.Path:
    if CACHE.joinpath("manifest.json").is_file() and (
        CACHE.joinpath("manifest.json").stat().st_mtime >= SCENE.stat().st_mtime
    ):
        return CACHE

    binary = ROOT / "target" / "debug" / "ondine"
    if not binary.is_file():
        subprocess.run(["cargo", "build", "--quiet", "-p", "ondine-cli"], cwd=ROOT, check=True)
    CACHE.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [str(binary), "build", str(SCENE), "--out", str(CACHE)],
        cwd=ROOT,
        check=True,
        stdout=subprocess.DEVNULL,
    )
    return CACHE


if __name__ == "__main__":
    print(ensure())
    sys.exit(0)
