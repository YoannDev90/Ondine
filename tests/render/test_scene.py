"""Sanity for a rendered scene that has no central motif."""

import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCENE = ROOT / "scenes" / "zen.ond"

sys.path.insert(0, str(ROOT / "tests"))
import pngutil  # noqa: E402

CACHE = ROOT / "tests" / "render" / ".scene"


def render() -> pathlib.Path:
    frame = CACHE / "frame-000.png"
    if frame.is_file() and frame.stat().st_mtime >= SCENE.stat().st_mtime:
        return frame
    subprocess.run(
        ["cargo", "build", "--quiet", "-p", "ondine-cli"], cwd=ROOT, check=True
    )
    CACHE.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [
            str(ROOT / "target" / "debug" / "ondine"),
            "preview",
            str(SCENE),
            "--frames",
            "1",
            "--fps",
            "30",
            "--size",
            "1920x1080",
            "--out",
            str(CACHE),
        ],
        cwd=ROOT,
        check=True,
        stdout=subprocess.DEVNULL,
    )
    return frame


def band_mean(frame, x_range, y_range, step=3):
    width, height, channels, rows = pngutil.decode(frame)
    total = 0.0
    samples = 0
    for y in range(y_range[0], y_range[1], step):
        row = rows[y]
        for x in range(x_range[0], x_range[1], step):
            offset = x * channels
            total += sum(row[offset : offset + 3]) / 3.0
            samples += 1
    return total / samples


def ink_channels(frame, y_range, step=2, threshold=150):
    """Mean r, g, b over drawn pixels inside a vertical band."""
    width, height, channels, rows = pngutil.decode(frame)
    totals = [0, 0, 0]
    count = 0
    for y in range(y_range[0], y_range[1], step):
        row = rows[y]
        for x in range(0, width, step):
            offset = x * channels
            pixel = row[offset : offset + 3]
            if sum(pixel) < threshold:
                continue
            for channel in range(3):
                totals[channel] += pixel[channel]
            count += 1
    if count == 0:
        return None
    return [total / count for total in totals]


def test_scene_file_is_the_canonical_one():
    assert SCENE.is_file(), "scenes/zen.ond is missing"


def test_frame_is_not_uniform():
    colours = pngutil.distinct_colours(render(), step=6)
    assert len(colours) > 16, f"only {len(colours)} distinct colours"


def test_the_lines_reach_both_edges():
    """No central motif: the filaments run the whole width, so neither edge is empty."""
    frame = render()
    width, height, _, _ = pngutil.decode(frame)
    third = width // 3
    left = band_mean(frame, (0, third), (0, height))
    right = band_mean(frame, (2 * third, width), (0, height))
    assert left > 12 and right > 12, f"left={left:.1f} right={right:.1f}"
    assert 0.7 < left / right < 1.4, f"left={left:.1f} right={right:.1f}"


def test_the_grey_palette_stays_grey():
    frame = render()
    _, height, _, _ = pngutil.decode(frame)
    ink = ink_channels(frame, (height // 4, 3 * height // 4))
    assert ink is not None, "no drawn pixels in the middle of the frame"
    red, green, blue = ink
    assert max(red, green, blue) > 60, f"strokes too dark: {ink}"
    assert max(abs(red - green), abs(green - blue)) < 26, f"not grey: {ink}"


def main() -> int:
    failures = 0
    for name, function in sorted(globals().items()):
        if name.startswith("test_") and callable(function):
            try:
                function()
                print(f"ok   {name}")
            except Exception as error:  # noqa: BLE001 - report, keep going
                failures += 1
                print(f"FAIL {name}: {type(error).__name__}: {error}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
