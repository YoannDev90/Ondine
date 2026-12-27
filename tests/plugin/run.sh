#!/bin/sh
# Runs the QML bridge test against a fake frame server.
# usage: run.sh <qml-import-root> <test.qml>
set -u

IMPORT_ROOT="$1"
TEST_QML="$2"
HERE=$(dirname "$0")
QML_BIN=${QML_BIN:-${QML:-/usr/lib/qt6/bin/qml}}
if [ ! -x "$QML_BIN" ]; then
    QML_BIN="$(cd "$(dirname "$0")/../.." && pwd)/build-cpp/bin/qmlrun"
fi
SOCKET=$(mktemp -u "${TMPDIR:-/tmp}/ondine-test-XXXXXX.sock")

python3 "$HERE/fake_frames.py" "$SOCKET" &
SERVER_PID=$!

# The qml runtime treats extra arguments as QML files, so the socket path is
# substituted into a throwaway copy of the test instead.
RENDERED=$(mktemp "${TMPDIR:-/tmp}/ondine-test-XXXXXX.qml")
sed "s|__ONDINE_SOCKET__|$SOCKET|" "$TEST_QML" > "$RENDERED"

# Give the fake server a moment to bind before QML connects.
sleep 0.3

"$QML_BIN" -I "$IMPORT_ROOT" --platform offscreen "$RENDERED"
STATUS=$?

kill "$SERVER_PID" 2>/dev/null
wait "$SERVER_PID" 2>/dev/null
rm -f "$SOCKET" "$RENDERED"
exit $STATUS
