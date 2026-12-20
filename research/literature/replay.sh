#!/usr/bin/env bash
set -eu
d=research/literature
export CARGO_TARGET_DIR="$PWD/target/literature"
sha256sum --quiet -c "$d/raw.sha256"
cargo test --manifest-path "$d/Cargo.toml" --locked
cargo run --manifest-path "$d/Cargo.toml" --locked
bash "$d/manifest.sh"
bash "$d/catalog.sh"
sha256sum -c "$d/results.sha256"
