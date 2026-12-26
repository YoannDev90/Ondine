#!/bin/sh
# Builds the Qt plugin and runs its QML integration test.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cmake -S "$ROOT" -B "$ROOT/build-cpp" -DCMAKE_BUILD_TYPE=Release >/dev/null
cmake --build "$ROOT/build-cpp" -j"$(nproc)" >/dev/null
ctest --test-dir "$ROOT/build-cpp" --output-on-failure
