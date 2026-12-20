#!/usr/bin/env bash
# Replay into a unique scratch tree. The original review material stays untouched.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
mkdir -p tmp/phase2
sha256sum --quiet -c benchmarks/phase_2/acquired.sha256
work=$(mktemp -d "$root/tmp/phase2/recheck.XXXXXX")
echo "$work"
export CARGO_TARGET_DIR="$root/target/campaign" RAYON_NUM_THREADS=6
cargo build --manifest-path experiments/phase_2/Cargo.toml --release --locked
bin="$CARGO_TARGET_DIR/release"
mkdir -p "$work"/{benchmarks/phase_2,research/phase_2,data/processed/phase_2,tmp/phase2}
for link in data/raw research/identity research/quality benchmarks/frozen_protocols tmp/phase2/source;do ln -s "$root/$link" "$work/$link";done
cd "$work"
"$bin/solventiq-campaign" prepare
for f in counts.csv partitions.csv split.sha256;do cmp "benchmarks/phase_2/$f" "$root/benchmarks/phase_2/$f";done
if [[ ${REBUILD_GEOMETRY:-0} == 1 ]];then
 "$root/.venv/bin/python" "$root/research/phase_2/conformers.py"
 "$root/target/steric/release/examples/volume"
 cmp research/phase_2/steric.csv "$root/research/phase_2/steric.csv"
else cp "$root/research/phase_2/steric.csv" research/phase_2/;fi
"$bin/fingerprints"
"$bin/sources"
"$bin/legacy"
cmp research/phase_2/legacy.json "$root/research/phase_2/legacy.json"
"$bin/articles"
for f in article_index.csv new_inventory.json journal_measurements.csv journal_results.json;do cmp "research/phase_2/$f" "$root/research/phase_2/$f";done
if [[ ${REBUILD_NIST:-1} == 1 ]];then "$bin/external2";else cp "$root/data/processed/phase_2/external.csv" data/processed/phase_2/;fi
for mode in dev final;do
 for task in graph model few mix temperature decision;do
 echo "$mode/$task"
 "$bin/solventiq-campaign" "$mode" "$task"
 done
done
"$bin/value"
CARGO_TARGET_DIR="$root/target/a07" cargo run --locked --release --manifest-path "$root/research/phase_2/feos/Cargo.toml"
"$root/.venv/bin/python" "$root/research/phase_2/verify.py"
sha256sum -c "$root/benchmarks/phase_2/science.sha256"
echo "Frozen results reproduced"
