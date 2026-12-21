#!/bin/bash
set -euo pipefail
dest=${1:?fresh directory}
export PATH="$PWD/tmp/phase_4/x/usr/bin:$PATH" LD_LIBRARY_PATH="$PWD/tmp/phase_4/x/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
# Keep the earlier rehearsal intact. Exercise the model control before the same mapped import.
sed '/^done$/a\
tap 552 220\
capture switched\
tap 1265 46\
sleep .55\
tap 82 244\
tap 418 173\
capture reciprocal' scripts/phase_4/screens.sh |sed '/^test "$(jq -r/i\
test "$(jq -r .analysis.core.curve "$SOLVENTIQ_HOME"/*.json)" = local-reciprocal-logx/1' |bash -s -- "$dest"
