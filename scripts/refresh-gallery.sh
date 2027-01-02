#!/bin/sh
# Regenerates docs/gallery/presets from the scenes themselves.
#
# `ondine scenes install` renders a 480x270 PNG per scene into a throwaway data
# dir; this script copies them into the gallery and, when Pillow is installed,
# reduces them to a palette so the repository stays small.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
export PATH="$HOME/.cargo/bin:$PATH"

cargo build --quiet --manifest-path "$ROOT/Cargo.toml" -p ondine-cli --bin ondine

DATA=$(mktemp -d "${TMPDIR:-/tmp}/ondine-gallery-XXXXXX")
trap 'rm -rf "$DATA"' EXIT

XDG_DATA_HOME="$DATA" "$ROOT/target/debug/ondine" scenes install > /dev/null

mkdir -p "$ROOT/docs/gallery/presets"
for scene in "$DATA"/ondine/scenes/*/preview.png; do
    name=$(basename "$(dirname "$scene")")
    cp "$scene" "$ROOT/docs/gallery/presets/$name.png"
done

if python3 -c "import PIL" 2> /dev/null; then
    python3 - "$ROOT/docs/gallery/presets" <<'PYTHON'
import pathlib
import sys

from PIL import Image

for path in sorted(pathlib.Path(sys.argv[1]).glob("*.png")):
    image = Image.open(path).convert("RGB")
    # 96 colours keeps the gradients smooth at thumbnail size and cuts the file
    # to a third, which matters for a gallery committed to git.
    image.quantize(colors=96, dither=Image.Dither.FLOYDSTEINBERG).save(path, optimize=True)
PYTHON
else
    echo "Pillow is not installed: the thumbnails stay uncompressed" >&2
fi

echo "gallery refreshed: $(ls "$ROOT/docs/gallery/presets"/*.png | wc -l) thumbnails"
