#!/usr/bin/env bash
# From the project root. All source files remain immutable.
set -euo pipefail
cargo test -p solventiq-data -p solventiq-schema -p solventiq-provenance
cargo build -p solventiq-data
binary="${CARGO_TARGET_DIR:-target}/debug/solventiq-data"
for file in data/raw/22648301/BigSolDBv2.2.csv data/raw/18660057/MixtureSolDB.csv; do
    name="$(basename "$file" .csv)"
    "$binary" ingest "$file" data/processed/ingestion data/quarantine/ingestion |
        cmp - "research/datasets/${name}_ingestion.json"
done
for format in xml json; do
    tar --occurrence=1 -Oxzf data/raw/nist/ThermoML.v2020-09-30.tgz "10.1007/s10765-005-5566-6.$format" |
        "$binary" article "$format" |
        sha256sum | grep -F 5f3500b56e95ff1fcd19c69152e953b5332bdb2eb9c371f232785c401e5aba06
done
