#!/bin/bash
# Launch only our program on a private X display. Argument 1 is a new capture folder.
set -euo pipefail
: "${B:?path to release binary}"
dest=$(realpath -m "$1")
mkdir "$dest"
w=$(mktemp -d)
export SOLVENTIQ_HOME=$w/library DISPLAY=:${WORKBENCH_DISPLAY:-238} XAUTHORITY=$w/auth LIBGL_ALWAYS_SOFTWARE=1
unset WAYLAND_DISPLAY
test ! -e "/tmp/.X11-unix/X${DISPLAY#:}"
touch "$XAUTHORITY"
xauth add "$DISPLAY" . "$(mcookie)"
Xvfb "$DISPLAY" -screen 0 1350x875x24 -auth "$XAUTHORITY" -nolisten tcp >"$w/x.log" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true' EXIT
sleep .7
kill -0 "$server"
launch(){
 "$B" "$@" >"$w/stdout" 2>"$w/stderr" &
 pid=$!
 id=$(timeout 12 xdotool search --sync --onlyvisible --name '^SolventIQ Workbench$' |head -1)
 xdotool windowfocus "$id"
 sleep .6
}
tap(){ xdotool mousemove "$1" "$2" click 1 mousemove 219 802; sleep .36; }
capture(){ import -window root "$dest/$1.png"; }
launch
i=0
for name in projects data curves comparison balance planning reports settings;do
 tap 85 "$((149+i*47))"; capture "$name"; i=$((i+1))
done
tap 80 196
cp workbench/example/measurements.csv "$w/input.csv"
tap 420 211
xdotool type --delay 9 "$w/input.csv"
tap 690 215
capture mapping
tap 457 401
tap 80 431
tap 340 265
sleep .5
first=$(ls -t "$SOLVENTIQ_HOME"/*review*.siq|head -1)
test "$(jq -r '.project.sources[0].file.name' "$SOLVENTIQ_HOME"/*.json)" = input.csv
mkdir "$w/check"
"$B" analyze "$first" "$w/check"
cmp <(jq -S .analysis "$w/check"/*.json) <(jq -S .analysis "$SOLVENTIQ_HOME"/*.json)
tap 78 150
tap 323 759
tap 1154 36
test -f "$SOLVENTIQ_HOME"/*" New campaign.siq"
kill "$pid"
wait "$pid" || true
launch open "$first"
tap 75 242
xdotool mousemove 820 439
sleep .3
capture reopened
tap 75 430
tap 337 264
sleep .5
test "$(find "$SOLVENTIQ_HOME" -name '*.pdf'|wc -l)" = 2
cmp <(jq -S .analysis "$w/check"/*.json) <(jq -S .analysis "$(ls -t "$SOLVENTIQ_HOME"/*.json|head -1)")
kill "$pid"
wait "$pid" || true
echo "Verified mapped import, new project, export, reopen and GUI/CLI equality in $w"
