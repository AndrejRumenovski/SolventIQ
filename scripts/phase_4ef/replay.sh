#!/bin/bash
# Called inside an exported checkout, never used on a release directory.
set -euo pipefail
umask 077
root=${1:?original project}
test "$PWD" != "$root"
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$PWD/build"
bash scripts/phase_4ef/intake.sh
.venv/bin/python scripts/phase_4ef/reference.py
bash scripts/phase_4ef/run.sh residual dev
cmp benchmarks/phase_4e/winner.txt "$root/benchmarks/phase_4e/winner.txt"
bash scripts/phase_4ef/run.sh final evaluate mix menu
sha256sum --quiet -c "$root/benchmarks/phase_4e/private.sha256"
for f in benchmarks/phase_4e/{binary,bnn,calibration,conditioned,coverage,dev,dissolution,external,final,menus,replicates,residuals,shots,dev-*,final-*}.csv;do cmp "$f" "$root/$f";done
echo "Exact archive replay of model artifacts, tables and traces passed"
