"""Structural checks for the Plasma wallpaper package."""

import json
import os
import pathlib
import re
import shutil
import subprocess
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


def test_kwin_script_declares_the_kwin_package_structure():
    """Plasma 6 finds KWin scripts through KPackage, not ServiceTypes alone."""
    metadata = json.loads(
        (ROOT / "plasma" / "kwin" / "ondine-focus" / "metadata.json").read_text(encoding="utf-8")
    )
    assert metadata["KPackageStructure"] == "KWin/Script", (
        "without it the KWin Scripts page does not list the script"
    )
    assert metadata["KPlugin"]["Id"] == "ondine-focus"
    assert metadata["X-Plasma-API"] == "javascript"
    assert metadata["X-Plasma-MainScript"] == "code/main.js"


def test_main_qml_is_a_wallpaper_item_using_host():
    text = (PACKAGE / "contents" / "ui" / "main.qml").read_text(encoding="utf-8")
    assert "WallpaperItem" in text
    assert "Host" in text
    assert "socketPath" in text


def test_config_page_matches_the_kcfg_schema():
    schema = (PACKAGE / "contents" / "config" / "main.xml").read_text(encoding="utf-8")
    entries = set(re.findall(r'<entry name="(\w+)"', schema))
    assert entries == {"Scene", "Endpoint", "SocketPath"}, entries

    page = (PACKAGE / "contents" / "ui" / "config.qml").read_text(encoding="utf-8")
    aliases = set(re.findall(r"cfg_(\w+)", page))
    assert aliases == entries, f"page exposes {aliases}, schema has {entries}"
    assert "Kirigami.FormLayout" in page
    assert "SceneLibrary.scenes" in page, "the gallery is drawn from SceneLibrary"
    assert "modelData.preview" in page, "every tile shows the scene's thumbnail"
    assert "/state" in page, "the page must report whether the daemon runs"


def test_config_page_is_laid_out_like_plasmas_image_page():
    """The page copies Plasma's image wallpaper page, so it looks native."""
    page = (PACKAGE / "contents" / "ui" / "config.qml").read_text(encoding="utf-8")
    assert "import org.kde.kcmutils as KCM" in page, "the KCM grid lives there"
    assert "KCM.GridView" in page, "the thumbnails must be Plasma's grid"
    assert "KCM.GridDelegate" in page, "the tiles must be Plasma's tile"
    assert "Kirigami.Separator" in page
    assert "Kirigami.InlineViewHeader" in page, "the section header carries the actions"
    assert page.index("Kirigami.FormLayout") < page.index("KCM.GridView"), (
        "the settings rows sit above the grid, as in Plasma's own page"
    )
    # A translated string with arguments must reach i18n() as arguments: Ki18n
    # prints (18N_ARGUMENT_MISSING) for a placeholder it never received.
    assert "i18n(message, ...args)" in page



def test_main_qml_reads_the_configuration():
    text = (PACKAGE / "contents" / "ui" / "main.qml").read_text(encoding="utf-8")
    assert "configuration" in text
    assert "settings.SocketPath or" in text or "settings.SocketPath ||" in text
    assert "Defaults.sceneFor(root.scene)" in text


def test_qml_files_are_syntactically_valid():
    linter = shutil.which("qmllint") or "/usr/lib/qt6/bin/qmllint"
    if not pathlib.Path(linter).is_file():
        print("skipping: qmllint missing")
        return
    for path in [
        PACKAGE / "contents" / "ui" / "config.qml",
        PACKAGE / "contents" / "ui" / "main.qml",
    ]:
        result = subprocess.run([linter, str(path)], capture_output=True, text=True)
        assert "[syntax]" not in result.stdout + result.stderr, result.stdout + result.stderr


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


def test_host_binds_the_palette_only_when_the_layer_declares_it():
    text = HOST.read_text(encoding="utf-8")
    assert "property real paletteShift: 0.5" in text, "the neutral default is the middle"
    assert 'if ("u_palette" in item)' in text, "a layer without the uniform must not be written"
    assert "sky.palette === undefined ? 0.5 : sky.palette" in text, (
        "a real zero is not a missing reading"
    )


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
