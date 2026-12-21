#!/bin/bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
: "${CARGO_TARGET_DIR:?dedicated build directory}"
for m in workbench/Cargo.toml Cargo.toml experiments/phase_{4bcd,4e}/Cargo.toml;do
 echo "=== $m ==="
 if [[ $m == Cargo.toml ]];then cargo fmt --check;else cargo fmt --manifest-path "$m" --check;fi
 cargo clippy --locked --all-targets --manifest-path "$m" -- -D warnings
 for profile in --release '';do
 cargo build --locked --manifest-path "$m" $profile
 cargo test --locked --manifest-path "$m" $profile
 done
done
