#!/bin/sh
# usage: run_library.sh <qml-import-root> <test.qml>
# Runs a QML test against a throwaway data directory full of fake scenes.
set -eu
IMPORT_ROOT="$1"
TEST_QML="$2"
HERE=$(dirname "$0")
ROOT=$(CDPATH= cd -- "$HERE/../.." && pwd)
QML_BIN=${QML_BIN:-${QML:-/usr/lib/qt6/bin/qml}}
if [ ! -x "$QML_BIN" ]; then
    QML_BIN="$ROOT/build-cpp/bin/qmlrun"
fi
DATA=$("$HERE/fake_scenes.sh")
trap 'rm -rf "$DATA"' EXIT
XDG_DATA_HOME="$DATA" timeout 120 "$QML_BIN" -I "$IMPORT_ROOT" --platform offscreen "$TEST_QML"
