#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
sha256sum -c benchmarks/frozen_protocols/evaluation.sha256
echo 'a48d0f76a9d1cda1ee46012b555a7488af2a276ad7e573f878da3fb63136a072  data/raw/extra/freesolv.tar.gz' | sha256sum -c -
cargo test --locked -p solventiq-evaluation
cargo build --locked --release -p solventiq-evaluation --bin solventiq-evaluation --example freesolv
tar -xzOf data/raw/extra/freesolv.tar.gz --wildcards '*/database.txt' | target/release/examples/freesolv
/usr/bin/time -f 'Wall %e s, user %U s, sys %S s, peak %M KiB' target/release/solventiq-evaluation
sha256sum -c benchmarks/results.sha256
