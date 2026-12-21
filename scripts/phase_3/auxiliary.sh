#!/usr/bin/env bash
set -euxo pipefail
export CARGO_NET_OFFLINE=true
m=experiments/phase_3/Cargo.toml
mkdir -p tmp/phase_3
w=$(mktemp -d "$PWD/tmp/phase_3/probes.XXXXXX")
rustfmt --edition 2021 --check experiments/phase_3/economics.rs
rustc --edition 2021 experiments/phase_3/economics.rs -o "$w/economics"
"$w/economics" | cmp - benchmarks/phase_3/economics.csv
rustc --edition 2021 -C target-cpu=native -O research/phase_2/bitmako.rs -o "$w/bitmako"
"$w/bitmako" >"$w/times.csv"
diff <(cut -d, -f1-5 "$w/times.csv") <(cut -d, -f1-5 benchmarks/phase_3/bitmako.csv)
for pkg in crates/review/Cargo.toml "$m";do
 cargo metadata --locked --manifest-path "$pkg" --format-version 1 | jq -r --arg pkg "$pkg" '.packages|sort_by(.name,.version)[]|[$pkg,.name,.version,.license,.repository]|@csv'
done >"$w/licenses.csv"
echo "$w"
