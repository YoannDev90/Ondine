#!/bin/sh
# Every suite: Rust crates, the QML bridge, the wallpaper package and the renderers.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
export PATH="$HOME/.cargo/bin:$PATH"

# Some distributions do not ship the `qml` tool; the runner built by CMake is
# equivalent for our purposes.
if ! command -v qml > /dev/null && [ ! -x /usr/lib/qt6/bin/qml ]; then
    export QML="${QML:-$ROOT/build-cpp/bin/qmlrun}"
fi

cargo test --manifest-path "$ROOT/Cargo.toml" --workspace
if command -v dbus-run-session > /dev/null; then
    dbus-run-session -- cargo test --manifest-path "$ROOT/Cargo.toml" -q -p ondine-signals --test media
    dbus-run-session -- cargo test --manifest-path "$ROOT/Cargo.toml" -q -p ondined --test focus --test focus_e2e
fi
"$ROOT/scripts/test-plugin.sh"
"$ROOT/tests/plasma/run.sh"
"$ROOT/tests/render/run.sh"
python3 "$ROOT/tests/render/test_scene.py"
python3 "$ROOT/tests/packaging/test_install.py"
"$ROOT/scripts/test-editors.sh"
