#!/bin/sh
# Renders Host.qml under Xvfb against the fake HTTP daemon and checks the grab.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
QML_BIN=${QML_BIN:-${QML:-/usr/lib/qt6/bin/qml}}
if [ ! -x "$QML_BIN" ]; then
    QML_BIN="$(cd "$(dirname "$0")/../.." && pwd)/build-cpp/bin/qmlrun"
fi
IMPORT_ROOT=${ONDINE_QML_IMPORT_ROOT:-$ROOT/build-cpp/src/plugin}

SCENE_DIR=$(python3 "$ROOT/tests/plasma/fixture.py")
PORT_FILE=$(mktemp "${TMPDIR:-/tmp}/ondine-port-XXXXXX")
GRAB_FILE=$(mktemp "${TMPDIR:-/tmp}/ondine-grab-XXXXXX.png")
RENDERED=$(mktemp "${TMPDIR:-/tmp}/ondine-host-XXXXXX.qml")

python3 "$ROOT/tests/plasma/fake_daemon.py" "$PORT_FILE" &
DAEMON_PID=$!

cleanup() {
    kill "$DAEMON_PID" 2>/dev/null || true
    wait "$DAEMON_PID" 2>/dev/null || true
    rm -f "$PORT_FILE" "$GRAB_FILE" "$RENDERED"
}
trap cleanup EXIT

# Wait for the fake daemon to report its port.
i=0
while [ ! -s "$PORT_FILE" ]; do
    i=$((i + 1))
    if [ "$i" -gt 100 ]; then
        echo "fake daemon did not start" >&2
        exit 1
    fi
    sleep 0.05
done
PORT=$(cat "$PORT_FILE")

sed -e "s|__ONDINE_ENDPOINT__|http://127.0.0.1:$PORT|" \
    -e "s|__ONDINE_SCENE__|file://$SCENE_DIR|" \
    -e "s|__ONDINE_GRAB__|$GRAB_FILE|" \
    "$ROOT/qml/host/tests/tst_host.qml" > "$RENDERED"

xvfb-run -a timeout 120 "$QML_BIN" -I "$IMPORT_ROOT" "$RENDERED"
python3 "$ROOT/tests/plasma/check_image.py" "$GRAB_FILE"
