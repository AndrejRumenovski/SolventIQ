#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
rustc --edition=2021 -C target-cpu=native -O research/phase_2/bitmako.rs -o tmp/phase2/search
target/campaign/release/fingerprints
/usr/bin/time -v tmp/phase2/search >benchmarks/phase_2/bitmako.csv
