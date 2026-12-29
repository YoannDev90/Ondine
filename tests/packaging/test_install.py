"""Checks that an installed prefix is enough to render a scene."""

import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCENE = ROOT / "scenes" / "cachy.ond"


def have(name, extra=()):
    if shutil.which(name) is not None:
        return True
    return any(pathlib.Path(path).is_file() for path in extra)


QML_FALLBACKS = ("/usr/lib/qt6/bin/qml", "/usr/bin/qml")


def main() -> int:
    runner = ROOT / "build-cpp" / "bin" / "qmlrun"
    if not have("cmake") or not (have("qml", QML_FALLBACKS) or runner.is_file()):
        print("skipping: cmake or a QML runtime is missing")
        return 0

    with tempfile.TemporaryDirectory() as workspace:
        workspace = pathlib.Path(workspace)
        build = workspace / "build"
        prefix = workspace / "prefix"

        subprocess.run(
            ["cmake", "-S", str(ROOT), "-B", str(build), "-DCMAKE_BUILD_TYPE=Release",
             "-DBUILD_TESTING=OFF", "-Wno-dev"],
            check=True,
            stdout=subprocess.DEVNULL,
        )
        subprocess.run(["cmake", "--build", str(build), "--parallel"], check=True,
                       stdout=subprocess.DEVNULL)
        subprocess.run(["cmake", "--install", str(build), "--prefix", str(prefix)],
                       check=True, stdout=subprocess.DEVNULL)

        qmldir = prefix / "lib" / "qt6" / "qml" / "org" / "ondine" / "bridge" / "qmldir"
        assert qmldir.is_file(), f"missing {qmldir}"
        metadata = prefix / "share" / "plasma" / "wallpapers" / "org.ondine.wallpaper" / "metadata.json"
        assert metadata.is_file(), f"missing {metadata}"
        assert json.loads(metadata.read_text(encoding="utf-8"))["KPlugin"]["Id"] == "org.ondine.wallpaper"
        assert (prefix / "lib" / "systemd" / "user" / "ondined.service").is_file()

        # Every scene in the source tree ships, and nothing else: `ondine scenes
        # install` and the README both promise the same set.
        scenes = prefix / "share" / "ondine" / "scenes"
        shipped = sorted(scene.name for scene in scenes.glob("*.ond"))
        source = sorted(scene.name for scene in (ROOT / "scenes").glob("*.ond"))
        assert shipped == source, f"shipped scenes: {shipped}"
        assert {"cachy.ond", "vellum.ond"} <= set(shipped), shipped

        kwin = prefix / "share" / "kwin" / "scripts" / "ondine-focus"
        kwin_metadata = json.loads((kwin / "metadata.json").read_text(encoding="utf-8"))
        assert kwin_metadata["KPackageStructure"] == "KWin/Script"
        assert kwin_metadata["KPlugin"]["Id"] == "ondine-focus"
        main_js = (kwin / "contents" / kwin_metadata["X-Plasma-MainScript"]).read_text(encoding="utf-8")
        assert "org.ondine.Signals" in main_js, "the script must call the daemon interface"
        assert "Focus" in main_js

        frames = workspace / "frames"
        environment = dict(os.environ)
        environment["ONDINE_QML_IMPORT_ROOT"] = str(prefix / "lib" / "qt6" / "qml")
        if not have("qml", QML_FALLBACKS):
            environment["QML"] = str(runner)
        subprocess.run(
            ["cargo", "run", "--quiet", "-p", "ondine-cli", "--bin", "ondine", "--",
             "preview", str(SCENE), "--frames", "2", "--fps", "10", "--size", "320x180",
             "--out", str(frames)],
            cwd=ROOT,
            env=environment,
            check=True,
            stdout=subprocess.DEVNULL,
        )
        assert (frames / "frame-001.png").is_file(), "the installed module rendered nothing"
        print(f"installed prefix renders: {frames / 'frame-001.png'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
