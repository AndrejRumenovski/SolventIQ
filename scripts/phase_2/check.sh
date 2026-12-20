#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
for package in experiments/phase_2 research/phase_2/feos;do
 export CARGO_TARGET_DIR="$PWD/target/campaign"
 if [[ $package == research/* ]];then export CARGO_TARGET_DIR="$PWD/target/a07";fi
 manifest=$package/Cargo.toml
 cargo fmt --manifest-path "$manifest" --all --check
 cargo clippy --manifest-path "$manifest" --workspace --all-targets --locked -- -D warnings
 cargo test --manifest-path "$manifest" --workspace --locked
done
CARGO_TARGET_DIR="$PWD/target/literature" cargo test --locked --manifest-path research/literature/Cargo.toml
bash scripts/verify_inputs.sh
sha256sum --quiet -c benchmarks/phase_2/{acquired,science}.sha256
