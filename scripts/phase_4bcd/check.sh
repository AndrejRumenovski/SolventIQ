#!/bin/bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
: "${CARGO_TARGET_DIR:?fresh absolute target directory}"
for m in workbench/Cargo.toml Cargo.toml experiments/phase_4bcd/Cargo.toml;do
 echo "=== $m ==="
 cargo build --release --manifest-path "$m" --locked
 cargo test --release --manifest-path "$m" --locked
 if [[ "$m" == Cargo.toml ]]; then cargo fmt --check; else cargo fmt --manifest-path "$m" --check; fi
 cargo clippy --locked --all-targets --manifest-path "$m" -- -D warnings
 cargo test --manifest-path "$m" --locked
done
