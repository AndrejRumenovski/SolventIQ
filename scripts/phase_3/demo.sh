#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/p3}"
cargo build --locked --offline --release -p solventiq-review
mkdir -p tmp/phase_3
work=$(mktemp -d "$PWD/tmp/phase_3/demo.XXXXXX")
d=experiments/phase_3/demo
"$CARGO_TARGET_DIR/release/solventiq-review" "$d/config.json" "$d/measurements.csv" "$work/report.json" --table
cmp "$work/report.json" "$d/expected.json"
printf 'Synthetic report matches the fixture. Saved in %s\n' "$work/report.json"
