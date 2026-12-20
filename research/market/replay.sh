#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo test --locked -p solventiq-cli --bin economics
cargo run --locked --release -p solventiq-cli --bin economics
sha256sum -c research/market/results.sha256
