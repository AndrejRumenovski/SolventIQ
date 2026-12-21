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
bash scripts/phase_4ef/run.sh final evaluate mix menu cosmo equilibrium physical-check
for tool in sets verify performance; do "$CARGO_TARGET_DIR/release/$tool";done
if [[ -f $root/data/processed/phase_4e/solprop.csv ]];then
 cp "$root/data/processed/phase_4e/solprop.csv" data/processed/phase_4e/
 sha256sum --quiet -c "$root/benchmarks/phase_4e/solprop-trace.sha256"
 for arg in --single "";do "$CARGO_TARGET_DIR/release/ambient" "$arg";done
 for f in benchmarks/phase_4e/ambient*.csv;do cmp "$f" "$root/$f";done
fi
cmp reports/phase_4f/PERFORMANCE.csv "$root/reports/phase_4f/PERFORMANCE.csv"
sha256sum --quiet -c "$root/benchmarks/phase_4e/private.sha256"
for f in benchmarks/phase_4e/{sets,alerts,cosmo,equilibrium,paired,binary,bnn,calibration,conditioned,coverage,dev,dissolution,external,final,menus,replicates,residuals,shots,dev-*,final-*}.csv;do cmp "$f" "$root/$f";done
echo "Exact archive replay of model artifacts, tables and traces passed"
