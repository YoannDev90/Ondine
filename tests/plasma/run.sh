#!/bin/sh
# Structural checks for the package plus the Host render test under Xvfb.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
python3 "$ROOT/tests/plasma/test_package.py"
"$ROOT/tests/plasma/run_host_test.sh"
