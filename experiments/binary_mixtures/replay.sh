#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
sha256sum -c experiments/binary_mixtures/protocol.sha256
cargo test --locked -p solventiq-mixtures
cargo build --release --locked -p solventiq-mixtures
target/release/solventiq-mixtures
sha256sum -c experiments/binary_mixtures/results.sha256
