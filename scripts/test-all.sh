#!/bin/sh
# Every suite: Rust crates, the QML bridge, the wallpaper package and the renderers.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)

cargo test --manifest-path "$ROOT/Cargo.toml" --workspace
"$ROOT/scripts/test-plugin.sh"
"$ROOT/tests/plasma/run.sh"
"$ROOT/tests/render/run.sh"
python3 "$ROOT/tests/render/test_swirl.py"
