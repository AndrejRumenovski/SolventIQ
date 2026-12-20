#!/usr/bin/env bash
# Run from a checkout with raw inputs. No acquisition or model API.
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/verify_inputs.sh
cargo test --locked --workspace --all-targets
bash tests/ingestion/replay.sh
cargo build --locked --release -p solventiq-cli
target/release/solprop
cargo run --locked --release -p solventiq-thermophysical
cargo run --locked --release -p solventiq-thermophysical --bin coverage
cargo run --locked --release -p solventiq-chemistry
cargo run --locked --release -p solventiq-quality
cargo run --locked --release -p solventiq-thermodynamics
bash research/literature/replay.sh
bash benchmarks/replay.sh
bash experiments/pure_solvents/replay.sh
bash research/ml/replay.sh
target/release/strict
target/release/audit_response
for scope in raw identified labelled;do
  target/release/transfer "$scope"
  target/release/challenge "$scope"
done
target/release/remeasure
target/release/external
bash experiments/binary_mixtures/replay.sh
bash research/crystallization/recovery_calculation_tests/replay.sh
bash research/optimization/retrospective_screening_experiments/replay.sh
rustc --edition 2021 research/thermodynamics/stability.rs -o target/stability
target/stability | cmp - research/thermodynamics/stability.csv
bash research/market/replay.sh
target/release/score
echo "Rust replay complete"
