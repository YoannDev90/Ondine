#!/bin/sh
# Regenerates the shipped scenes from the preset recipes. `scenes/cachy.ond` and
# `scenes/swirl.ond` are produced here too; the golden test fails if a committed
# file and its recipe ever disagree, so run this after changing a preset.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
export PATH="$HOME/.cargo/bin:$PATH"

cargo build --quiet --manifest-path "$ROOT/Cargo.toml" -p ondine-cli --bin ondine

for scene in cachy caustic nebula emberfall tide frost moss signal dusk glacier; do
    "$ROOT/target/debug/ondine" combine --recipe "$scene" \
        --name "$scene" --out "$ROOT/scenes/$scene.ond" > /dev/null
done
echo "scenes refreshed: $(ls "$ROOT/scenes"/*.ond | wc -l) files"
