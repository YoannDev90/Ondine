#!/bin/sh
# Renders the example scene to frames and checks they are not blank and move.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
OUT=$(mktemp -d "${TMPDIR:-/tmp}/ondine-render-XXXXXX")
trap 'rm -rf "$OUT"' EXIT

cargo build --quiet --manifest-path "$ROOT/Cargo.toml" -p ondine-cli
"$ROOT/target/debug/ondine" preview "$ROOT/scenes/cachy.ond" \
    --frames 4 --fps 12 --size 480x270 --out "$OUT"
python3 "$ROOT/tests/render/test_not_blank.py" "$OUT"
python3 "$ROOT/tests/render/test_filaments.py"
python3 "$ROOT/tests/render/test_stars.py"
python3 "$ROOT/tests/render/test_palette.py"
python3 "$ROOT/tests/render/test_frozen.py"
