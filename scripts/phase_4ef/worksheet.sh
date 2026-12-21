#!/bin/bash
set -euo pipefail
: "${B:?path to Workbench}"
umask 077
export CARGO_TARGET_DIR=$(mktemp -d) CALC="$PWD/tmp/phase_4/lo" PYTHONPATH="$PWD/tmp/phase_4/py"
mkdir "$CARGO_TARGET_DIR/office"
ln -s "$PWD/tmp/phase_4/calc/local" "$CARGO_TARGET_DIR/office/root"
"$CALC" --headless --terminate_after_init || test "$?" = 81
"$CALC" --version
.venv/bin/python scripts/phase_4/worksheet.py "$1"
