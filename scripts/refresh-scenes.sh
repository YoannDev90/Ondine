#!/bin/sh
# Regenerates the shipped scenes from the preset recipes. The list comes from the
# catalogue, so a new recipe only needs a run of this script; the golden test
# fails if a committed file and its recipe ever disagree.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
export PATH="$HOME/.cargo/bin:$PATH"

cargo build --quiet --manifest-path "$ROOT/Cargo.toml" -p ondine-cli --bin ondine

scenes=$("$ROOT/target/debug/ondine" presets --json \
    | python3 -c 'import json, sys; print(" ".join(row["name"] for row in json.load(sys.stdin) if row["kind"] == "scene"))')

for scene in $scenes; do
    "$ROOT/target/debug/ondine" combine --recipe "$scene" \
        --name "$scene" --out "$ROOT/scenes/$scene.ond" > /dev/null
done

# A scene dropped from the catalogue must not linger on disk.
for file in "$ROOT/scenes"/*.ond; do
    name=$(basename "$file" .ond)
    case " $scenes " in
        *" $name "*) ;;
        *) rm "$file" && echo "removed stale scene: $name" ;;
    esac
done

echo "scenes refreshed: $(ls "$ROOT/scenes"/*.ond | wc -l) files"
