#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
sha256sum -c research/crystallization/protocol.sha256
cargo test --locked -p solventiq-crystallization
cargo run --release --locked -p solventiq-crystallization
(cd research/crystallization && sha256sum -c results.sha256)
