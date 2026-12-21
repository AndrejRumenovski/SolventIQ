#!/bin/bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
for m in workbench/Cargo.toml experiments/phase_4/Cargo.toml;do
 cargo fmt --manifest-path "$m" --check
 cargo clippy --manifest-path "$m" --all-targets --locked -- -D warnings
 cargo test --manifest-path "$m" --locked
 cargo build --manifest-path "$m" --release --locked
done
