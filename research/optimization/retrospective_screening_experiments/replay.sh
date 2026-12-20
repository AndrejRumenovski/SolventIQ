#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
sha256sum -c research/optimization/protocol.sha256
cargo test --locked -p solventiq-optimization
cargo run --locked --release -p solventiq-optimization
cargo run --locked --release -p solventiq-optimization --example shortfalls
cargo run --locked --release -p solventiq-optimization --example direct
(cd research/optimization && sha256sum -c results.sha256)
