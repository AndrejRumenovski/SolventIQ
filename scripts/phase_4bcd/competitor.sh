#!/bin/bash
set -euo pipefail
root=$PWD
w=$(mktemp -d "$PWD/tmp/refresh.XXXXXX")
mkdir -p "$w"/{data/processed/phase_2/final,tmp/phase2,benchmarks/phase_2}
ln -s "$root/data/raw" "$w/data/"
ln -s "$root/data/processed/phase_2/final/blind.csv" "$w/data/processed/phase_2/final/"
ln -s "$root"/tmp/phase2/{source,mordred.npz} "$w/tmp/phase2/"
cd "$w"
echo "$w"
/usr/bin/time -v "$root/tmp/phase2/competitor/bin/python" "$root/research/phase_2/comparator.py"
"$root/.venv/bin/python" "$root/research/phase_2/paired.py"
for f in benchmarks/phase_2/fastsolv*.json data/processed/phase_2/final/fastsolv.csv; do cmp "$f" "$root/$f"; done
echo "External tables and predictions match"
