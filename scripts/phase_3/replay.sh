#!/usr/bin/env bash
# Use from the repository root with original snapshots. Generated traces stay private.
set -euxo pipefail
export CARGO_NET_OFFLINE=true RAYON_NUM_THREADS=6
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/p3}"
base=8a8ebc6b84ca3c8a67614d4e0b75b5f2bc479e74
phase2=${PHASE2_PROCESSED:-$PWD/data/processed/phase_2}
git show "$base:Cargo.lock" | sha256sum | grep -F "$(awk '$2=="Cargo.lock"{print $1}' benchmarks/phase_3/freeze.sha256)"
bash scripts/verify_inputs.sh
sha256sum --quiet -c benchmarks/phase_3/acquired.sha256
cargo build --release --locked --manifest-path experiments/phase_3/Cargo.toml
root=$PWD
mkdir -p tmp/phase_3
work=$(mktemp -d "$PWD/tmp/phase_3/replay.XXXXXX")
cd "$work"
mkdir -p data/processed/phase_3 benchmarks/phase_3
for f in research reports data/raw benchmarks/phase_2 benchmarks/frozen_protocols experiments;do ln -s "$root/$f" "$f";done
ln -s "$phase2" data/processed/phase_2
grep -v '  Cargo.lock$' "$root/benchmarks/phase_3/freeze.sha256"|sha256sum --quiet -c -
for f in 13304980:ph 13257483:mo;do unzip -p data/raw/phase_3/"${f#*:}"*zip | pdftotext -layout - "data/processed/phase_3/${f%:*}.txt";done
for task in source forest rank mix decision diagnostics;do
 /usr/bin/time -f "$task,%e,%U,%S,%M" "$CARGO_TARGET_DIR/release/solventiq-study" "$task"
done
sha256sum --quiet -c "$root/benchmarks/phase_3/results.sha256"
echo "Replayed in $work"
