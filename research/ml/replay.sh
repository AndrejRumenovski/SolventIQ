#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
sha256sum -c research/ml/training_protocols/frozen.sha256
cargo test --locked --release -p solventiq-ml
cargo build --locked --release -p solventiq-ml
/usr/bin/time -f '%e seconds, %M KiB' target/release/solventiq-ml
sha256sum -c research/ml/benchmark_models/results.sha256
