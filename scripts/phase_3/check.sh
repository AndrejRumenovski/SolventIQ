#!/usr/bin/env bash
set -euxo pipefail
export CARGO_NET_OFFLINE=true
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/p3}"
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked --all-targets
m=experiments/phase_3/Cargo.toml
cargo fmt --manifest-path "$m" --check
cargo clippy --manifest-path "$m" --locked --all-targets -- -D warnings
cargo test --manifest-path "$m" --locked
cargo build --locked --release -p solventiq-review
mkdir -p tmp/phase_3
work=$(mktemp -d "$PWD/tmp/phase_3/demo.XXXXXX")
demo=experiments/phase_3/demo
"$CARGO_TARGET_DIR/release/solventiq-review" "$demo/config.json" "$demo/measurements.csv" "$work/review.json"
cmp "$work/review.json" "$demo/expected.json"
sha256sum --quiet -c benchmarks/phase_2/science.sha256 reports/phase_2/package.sha256
