#!/bin/bash
# Test a new local archive with both profiles. The GUI scripts require an unused private display.
set -euo pipefail
umask 077
dir=${1:?package directory}
w=$(mktemp -d "$PWD/tmp/package-check.XXXXXXXX")
s=scripts/phase_4bcd
(cd "$dir"; sha256sum -c package.sha256; cat package.sha256)
tar -xzf "$dir/SolventIQ-Workbench-linux-x86_64.tar.gz" -C "$w"
p="$w/SolventIQ-Workbench"
(cd "$p"; sha256sum --quiet -c SHA256SUMS; wc -l SHA256SUMS notices/unresolved.txt; sha256sum solventiq-workbench)
export B="$p/solventiq-workbench" PATH="$PWD/tmp/phase_4/x/usr/bin:$PATH" LD_LIBRARY_PATH="$PWD/tmp/phase_4/x/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
bash scripts/phase_4/screens.sh "$w/direct" |tee "$w/direct.log"
bash "$s/desktop.sh" "$w/inverse" |tee "$w/inverse.log"
logs=()
for mode in direct inverse;do
 loc=$(awk '/Verified mapped import/{print $NF}' "$w/$mode.log")
 test -n "$loc"
 logs+=("$loc/library")
done
.venv/bin/python "$s/check_reports.py" "${logs[@]}"
echo "$w"
