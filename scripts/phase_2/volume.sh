#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
d=tmp/phase2/steric-test
mkdir -p "$d/examples"
if [[ ! -f $d/src/lib.rs ]]; then
 tar -xzf data/raw/phase_2/StericX-*.tar.gz -C "$d" --strip-components=1 --wildcards '*/src/*' '*/Cargo.toml' '*/Cargo.lock'
fi
grep -qF "[workspace]" "$d/Cargo.toml" || printf "\n[workspace]\n" >> "$d/Cargo.toml"
cp research/phase_2/volume.rs "$d/examples/volume.rs"
CARGO_TARGET_DIR="$PWD/target/steric" cargo run --manifest-path "$d/Cargo.toml" --locked --release --no-default-features --example volume
