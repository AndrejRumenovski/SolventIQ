#!/bin/bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
d=benchmarks/phase_4
sha256sum --quiet -c "$d/inputs.sha256"
w=$(mktemp -d)
m=experiments/phase_4/Cargo.toml
cargo run --release --manifest-path "$m" --locked --bin stress -- "$w"
for file in width robustness conditioning;do cmp "$w/$file.csv" "$d/$file.csv";done
rustfmt --edition 2021 --check experiments/phase_4/economics.rs
rustc --edition 2021 experiments/phase_4/economics.rs -o "$w/economics"
"$w/economics" |cmp - "$d/economics.csv"
.venv/bin/python scripts/phase_4/verify.py workbench/example/review |cmp - "$d/verification.json"
loc=$(bash scripts/phase_4/security.sh)
for file in dependencies advisories; do cmp "$loc/$file.csv" "research/phase_4/$file.csv";done
echo "Replayed scientific, economic and security tables in scratch directories"
