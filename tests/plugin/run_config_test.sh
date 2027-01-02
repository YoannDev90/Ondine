#!/bin/sh
# usage: run_config_test.sh <qml-import-root>
#
# The config page imports org.kde.kirigami and org.kde.kcmutils. On a machine
# without them the page cannot load, so there is nothing to check and the test
# skips (exit 77) instead of reporting a failure that names our page.
set -eu
IMPORT_ROOT="$1"
HERE=$(dirname "$0")
ROOT=$(CDPATH= cd -- "$HERE/../.." && pwd)
QML_BIN=${QML_BIN:-${QML:-/usr/lib/qt6/bin/qml}}
if [ ! -x "$QML_BIN" ]; then
    QML_BIN="$ROOT/build-cpp/bin/qmlrun"
fi

PROBE=$(mktemp "${TMPDIR:-/tmp}/ondine-kde-XXXXXX.qml")
trap 'rm -f "$PROBE"' EXIT
# Qt.exit only runs when the imports resolved: without it `qml` keeps its event
# loop running on a component that loaded fine, and the probe would time out.
printf 'import QtQuick\nimport org.kde.kirigami\nimport org.kde.kcmutils\nItem { Component.onCompleted: Qt.exit(0) }\n' > "$PROBE"
if ! timeout 30 "$QML_BIN" --platform offscreen "$PROBE" > /dev/null 2>&1; then
    echo "SKIP: org.kde.kirigami and org.kde.kcmutils are missing" \
        "(Arch: kirigami; Debian: qml6-module-org-kde-kirigami)"
    exit 77
fi

"$HERE/run_library.sh" "$IMPORT_ROOT" "$HERE/config_test.qml"
