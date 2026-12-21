#!/bin/bash
set -euo pipefail
umask 077
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ef}" RAYON_NUM_THREADS=6
m=experiments/phase_4e/Cargo.toml
mkdir -p data/processed/phase_4e benchmarks/phase_4e
cargo build --locked --release --manifest-path "$m"
for stage in "$@"; do
 /usr/bin/time -f '%e seconds elapsed %M KiB peak' "$CARGO_TARGET_DIR/release/solventiq-ef" "$stage"
done
