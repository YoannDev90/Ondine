#!/bin/sh
# The editor tooling: the TextMate grammar, the tree-sitter grammar and the copy
# of the queries that Zed needs. Skips the tree-sitter part when the CLI is not
# installed; the JSON check and the copy check always run.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
TS="$ROOT/editors/tree-sitter-ond"

python3 - "$ROOT" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
for rel in (
    "editors/vscode/syntaxes/ond.tmLanguage.json",
    "editors/vscode/package.json",
    "editors/vscode/language-configuration.json",
    "editors/tree-sitter-ond/tree-sitter.json",
    "editors/tree-sitter-ond/src/node-types.json",
):
    json.loads((root / rel).read_text())
print("editor manifests: json ok")
PY

# Zed extensions cannot include files from outside their own directory, and
# `vsce` reads the licence next to package.json: both are copies to keep honest.
cmp "$TS/queries/highlights.scm" "$ROOT/editors/zed/languages/ond/highlights.scm"
cmp "$ROOT/LICENSE" "$ROOT/editors/vscode/LICENSE"

if ! command -v tree-sitter > /dev/null 2>&1; then
    echo "tree-sitter not installed: skipping the grammar tests"
    exit 0
fi

cd "$TS"
tree-sitter test
for f in "$ROOT"/scenes/*.ond; do
    tree-sitter parse --quiet "$f" || { echo "FAIL $f"; exit 1; }
done
echo "every scene parses"
