#!/usr/bin/env bash
set -euxo pipefail
root=$PWD
mkdir -p tmp/phase_3
work=$(mktemp -d "$root/tmp/phase_3/original.XXXXXX")
git archive 8a8ebc6b84ca3c8a67614d4e0b75b5f2bc479e74 | tar -xC "$work"
mkdir -p "$work/tmp/phase2"
for f in .venv data/raw data/archives tmp/phase2/source target; do ln -s "$root/$f" "$work/$f"; done
cd "$work"
export CARGO_NET_OFFLINE=true
sha256sum -c reports/verification/archive.sha256 benchmarks/phase_2/{archive,external}.sha256 reports/phase_2/package.sha256
bash scripts/phase_2/check.sh
bash scripts/phase_2/replay.sh
