#!/usr/bin/env bash
# Validate the workspace, the stand-alone article extractor, and the archived results.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p tmp reports/verification
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets --locked > tmp/workspace-tests.log 2>&1
CARGO_TARGET_DIR="$PWD/target/literature" cargo test --locked --manifest-path research/literature/Cargo.toml > tmp/literature-tests.log 2>&1
for log in tmp/{workspace,literature}-tests.log;do
 awk -v suite="$log" '/^test result:/{p+=$4;f+=$6;i+=$8}END{print suite,p,"passed",f,"failed",i,"ignored";exit(f>0||p<1)}' "$log"
done | tee reports/verification/test_counts.txt
bash scripts/verify_inputs.sh
sha256sum --quiet -c research/intellectual_property/locks.sha256
sha256sum --quiet -c benchmarks/results.sha256 experiments/{pure_solvents,binary_mixtures}/results.sha256 research/{market,literature}/results.sha256 research/ml/benchmark_models/results.sha256
(cd research/optimization && sha256sum --quiet -c results.sha256)
(cd research/crystallization && sha256sum --quiet -c results.sha256)
sha256sum --quiet -c research/quality/results.sha256 reports/verification/results.sha256
bash scripts/results.sh | cmp - reports/results.json
echo 'Scientific and commercial result hashes verified'
