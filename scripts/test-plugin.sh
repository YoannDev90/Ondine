#!/bin/sh
# Builds the Qt plugin and runs its QML integration test.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cmake -S "$ROOT" -B "$ROOT/build-cpp" -DCMAKE_BUILD_TYPE=Release >/dev/null
cmake --build "$ROOT/build-cpp" -j"$(nproc)" >/dev/null
# Kirigami's page asks the session bus for its configuration module; without
# one it can block instead of loading.
if command -v dbus-run-session > /dev/null; then
    dbus-run-session -- ctest --test-dir "$ROOT/build-cpp" --output-on-failure
else
    ctest --test-dir "$ROOT/build-cpp" --output-on-failure
fi
