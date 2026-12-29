#!/bin/sh
# Builds a throwaway data directory with two built scenes, one of them with a
# thumbnail, and one directory that was never built. Prints the directory.
set -eu
DATA=$(mktemp -d "${TMPDIR:-/tmp}/ondine-scenes-XXXXXX")
ROOT="$DATA/ondine/scenes"
mkdir -p "$ROOT/alpha/build" "$ROOT/beta/build" "$ROOT/unbuilt"
printf '{"generation":0,"hash":"x","layers":[],"background":"#000000"}\n' > "$ROOT/alpha/build/manifest.json"
# The source is what the tile's subtitle is read from.
printf 'scene "alpha" { }\non cpu.load > 0.5 { }\n' > "$ROOT/alpha/scene.ond"
printf '{"generation":0,"hash":"y","layers":[],"background":"#000000"}\n' > "$ROOT/beta/build/manifest.json"
# A real 1x1 PNG, so the gallery can decode it instead of logging an error.
python3 - "$ROOT/alpha/preview.png" <<'PYTHON'
import base64
import pathlib
import sys

pathlib.Path(sys.argv[1]).write_bytes(
    base64.b64decode(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg=="
    )
)
PYTHON
ln -s "scenes/alpha" "$DATA/ondine/current"
echo "$DATA"
