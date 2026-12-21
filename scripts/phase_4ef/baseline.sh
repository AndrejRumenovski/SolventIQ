#!/bin/bash
# Invoke from original e530b6c tree before changing scientific sources.
set -euo pipefail
umask 077
b=benchmarks/phase_4e
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$PWD/target/4bcd-clean"
old=$(mktemp -d)
git archive bd682fe | tar xf - -C "$old"
(cd "$old"; sha256sum --quiet -c benchmarks/phase_4/artifacts.sha256)
echo "4A manifest verified at bd682fe"
bash scripts/verify_inputs.sh
for f in benchmarks/phase_{2/acquired,2/archive,3/acquired,2/science,2/external,4bcd/artifacts}.sha256 reports/verification/{archive,results}.sha256;do echo "$f";sha256sum --quiet -c "$f";done
bash scripts/phase_4bcd/check.sh > "$b/qa-baseline.log" 2>&1
bash scripts/phase_4bcd/replay.sh > "$b/replay.log" 2>&1
