#!/bin/bash
set -euo pipefail
m=workbench/Cargo.toml
w=$(mktemp -d)
cargo tree --locked --manifest-path "$m" --target x86_64-unknown-linux-gnu -e normal,build --prefix none --no-dedupe |awk '{print $1" "$2}' |sort -u >"$w/graph"
cargo metadata --locked --manifest-path "$m" --format-version 1 --filter-platform x86_64-unknown-linux-gnu |jq -r --rawfile graph "$w/graph" '.packages |sort_by(.name,.version)[]|select(.name as $n|.version as $v|($graph|split("\n")|index($n+" v"+$v)))|[.name,.version,.license,.repository]|@csv' >"$w/dependencies.csv"
unzip -p data/raw/phase_4/crates-osv.zip | jq -c . |cargo run -q --locked --manifest-path experiments/phase_4/Cargo.toml --bin advisories -- "$w/graph" >"$w/advisories.csv"
echo "$w"
