#!/bin/bash
set -euo pipefail
root=$PWD
export CARGO_NET_OFFLINE=true RAYON_NUM_THREADS=6
d=$(mktemp -d "$PWD/tmp/probes.XXXXXXXX")
mkdir -p "$d"/{tmp/phase2,research/phase_2,benchmarks/phase_2}
ln -s "$root/data" "$d/"
ln -s "$root/research/identity" "$d/research/"
ln -s "$root/tmp/phase2/source" "$d/tmp/phase2/"
cargo build --release --manifest-path research/phase_2/feos/Cargo.toml --locked --target-dir "$root/target/p3"
cmp research/phase_2/volume.rs tmp/phase2/steric-test/examples/volume.rs
cargo build --manifest-path tmp/phase2/steric-test/Cargo.toml --locked --release --no-default-features --example volume --target-dir "$root/target/steric"
cd "$d"
/usr/bin/time -v "$root/target/p3/release/solventiq-feos-audit"
for x in benchmarks/phase_2/feos.{csv,json};do cmp "$x" "$root/$x";done
echo "FeOs matched"
/usr/bin/time -v "$root/target/steric/release/examples/volume"
cmp research/phase_2/steric.csv "$root/research/phase_2/steric.csv"
echo "StericX matched"
