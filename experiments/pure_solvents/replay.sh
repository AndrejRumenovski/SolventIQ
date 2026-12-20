#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
sha256sum -c experiments/pure_solvents/protocol.sha256 data/manifests/22648301-BigSolDBv2.2{,_solid_forms,_methods}.csv.sha256
cargo test --release -p solventiq-solubility
cargo build --release -p solventiq-solubility
target/release/solventiq-solubility
sha256sum -c experiments/pure_solvents/results.sha256
