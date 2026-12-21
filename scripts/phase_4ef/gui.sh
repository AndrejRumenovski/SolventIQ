#!/bin/bash
set -euo pipefail
export PATH="$PWD/tmp/phase_4/x/usr/bin:$PATH" LD_LIBRARY_PATH="$PWD/tmp/phase_4/x/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" WORKBENCH_DISPLAY=251
# Inherit the legacy private X setup, authentication and window helpers.
sed '/^i=0/,$d' scripts/phase_4/screens.sh > "$1.script"
cat >>"$1.script" <<'END'
tap 89 526
tap 707 184
tap 273 517
tap 820 519
sleep .7
capture study
tap 80 429
capture reports
tap 342 264
sleep .8
test "$(jq '.analysis.study.grid|length' "$SOLVENTIQ_HOME"/*.json)" = 101
pdftotext "$SOLVENTIQ_HOME"/*.pdf "$w/report.txt"
grep 'ideal x' "$w/report.txt"
grep 'INTERPOLATED' "$w/report.txt"|head -1
tap 640 263
sleep .65
backup=$(find "$SOLVENTIQ_HOME" -name '*backup*.siq' -print -quit)
test -n "$backup"
mkdir "$w/check"
"$B" analyze "$backup" "$w/check"
cmp <(jq -S .analysis "$w/check"/*.json) <(jq -S .analysis "$SOLVENTIQ_HOME"/*.json)
tap 495 263
sleep .45
profile=$(find "$SOLVENTIQ_HOME" -name '*.siqm' -print -quit)
test -n "$profile"
kill "$pid"
wait "$pid" || true
launch open "$backup"
tap 80 526
capture restored
tap 80 196
tap 420 211
xdotool type --delay 4 "$profile"
tap 690 215
sleep .45
capture imported
test "$(jq -r .format "$profile")" = solventiq/profile/1
tap 80 526
sleep .3
tap 273 517
tap 1260 37
sleep .5
tap 80 429
tap 342 264
sleep .65
test "$(find "$SOLVENTIQ_HOME" -name '*.pdf'|wc -l)" = 2
test "$(jq '.analysis.study.grid|length' "$(ls -t "$SOLVENTIQ_HOME"/*.json|head -1)")" = 101
kill "$pid"
wait "$pid" || true
echo "Study, reports, profile, backup, GUI restart and CLI parity passed at $w"
END
bash "$1.script" "$1"
