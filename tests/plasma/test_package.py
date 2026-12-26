"""Structural checks for the Plasma wallpaper package."""

import json
import os
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "plasma" / "org.ondine.wallpaper"
HOST = ROOT / "qml" / "host" / "Host.qml"

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import fixture  # noqa: E402


def test_metadata_declares_wallpaper_package():
    metadata = json.loads((PACKAGE / "metadata.json").read_text(encoding="utf-8"))
    assert metadata["KPackageStructure"] == "Plasma/Wallpaper"
    plugin = metadata["KPlugin"]
    assert plugin["Id"] == "org.ondine.wallpaper"
    assert plugin["Name"] == "Ondine"
    assert plugin["License"] == "MIT"
    assert plugin["Icon"] == "preferences-desktop-wallpaper"
    assert plugin["Description"]
    assert plugin["MimeTypes"] == []


def test_main_qml_is_a_wallpaper_item_using_host():
    text = (PACKAGE / "contents" / "ui" / "main.qml").read_text(encoding="utf-8")
    assert "WallpaperItem" in text
    assert "Host" in text
    assert "socketPath" in text


def test_host_exposes_documented_properties():
    text = HOST.read_text(encoding="utf-8")
    for declaration in [
        "property url socketPath",
        "property url endpoint",
        "property url sceneDir",
        "property string transport",
    ]:
        assert declaration in text, f"missing {declaration}"


def test_manifest_convention_files_exist():
    directory = fixture.ensure()
    manifest = json.loads((directory / "manifest.json").read_text(encoding="utf-8"))

    assert manifest["channel_order"] == ["energy", "reach", "phase", "spread", "tint", "glow"]
    assert manifest["layers"], "manifest declares no layers"
    for layer in manifest["layers"]:
        assert (directory / layer["qml"]).is_file(), layer["qml"]
        assert (directory / layer["shader"]).is_file(), layer["shader"]
    assert (directory / f"manifest.{manifest['hash']}.json").is_file()


def test_activate_publishes_where_defaults_look():
    """`ondine activate` must land exactly on Defaults.sceneDir."""
    import subprocess
    import tempfile

    with tempfile.TemporaryDirectory() as data:
        environment = dict(os.environ, XDG_DATA_HOME=data)
        environment.pop("ONDINE_DATA_DIR", None)
        subprocess.run(
            ["cargo", "run", "--quiet", "-p", "ondine-cli", "--bin", "ondine", "--",
             "activate", str(fixture.SCENE)],
            cwd=ROOT,
            env=environment,
            check=True,
            stdout=subprocess.DEVNULL,
        )
        scene_dir = pathlib.Path(data) / "ondine" / "current" / "build"
        manifest = json.loads((scene_dir / "manifest.json").read_text(encoding="utf-8"))
        assert manifest["layers"], "activation produced no layers"
        assert (scene_dir / manifest["layers"][0]["shader"]).is_file()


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
