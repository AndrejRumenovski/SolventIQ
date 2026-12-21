#!/bin/bash
# Run from a committed working tree. All generated evidence stays separate.
set -euo pipefail
umask 077
root=$PWD
b=benchmarks/phase_4bcd
s=scripts/phase_4bcd
t=data/processed/phase_4bcd
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/4bcd-clean}" CARGO_NET_OFFLINE=true
export PYTHONPATH="$PWD/tmp/phase_4/py" RAYON_NUM_THREADS=6
py="$root/.venv/bin/python"
for p in acquired inputs selection local;do sha256sum -c --quiet "$b/$p.sha256";done
grep -v '  workbench/Cargo.lock$' "$b/freeze.sha256" |sha256sum -c --quiet -
test "$(git show bd682fe:workbench/Cargo.lock|sha256sum|cut -d' ' -f1)" = "$(awk '$2=="workbench/Cargo.lock"{print $1}' "$b/freeze.sha256")"
dest=$(mktemp -d "$root/tmp/replicate.XXXXXXXX")
echo "Isolated replay at $dest"
git archive HEAD |tar xf - -C "$dest"
cd "$dest"
mkdir -p "$t" data/processed/phase_2/dev
ln -s "$root/data/raw" data/
ln -s "$root/data/processed/phase_3" data/processed/
ln -s "$root"/data/processed/phase_2/{final,features.json,assignments.csv,flags.csv} data/processed/phase_2/
unzip -p data/raw/phase_4bcd/data.zip data/DISSOLVE2-ANIONS.csv > "$t/anions.csv"
cargo build -q --release --locked --manifest-path experiments/phase_4bcd/Cargo.toml
bin="$CARGO_TARGET_DIR/release"
"$bin/ingestion"
"$bin/solventiq-campaign" dev
cmp "$b/choice.txt" "$root/$b/choice.txt"
"$bin/solventiq-campaign" score
"$bin/panels"
"$bin/decisions"
for f in checks.csv conditional.csv profiles.csv quality.csv leeds.csv;do cmp "$b/$f" "$root/$b/$f";done
for f in dev.csv score.csv checks.csv conditional.csv profiles.csv;do cmp "$t/$f" "$root/$t/$f";done
"$py" "$s/verify.py" > replay.json
cmp replay.json "$root/$b/reference.json"
"$py" "$s/feos_reference.py" > feos.json
cmp feos.json "$root/$b/feos_reference.json"
"$py" "$s/chemistry.py" > chemistry.json
cmp chemistry.json "$root/$b/chemistry.json"
echo 'All five Rust prediction traces, five tables and three reference summaries matched.'
"$py" "$s/external_decisions.py" > external-check.json
cmp external-check.json "$root/$b/external.json"
echo 'Exposure-stratified external decision metrics matched.'
