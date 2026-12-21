#!/bin/bash
set -euo pipefail
umask 077
root=$PWD
d=$(mktemp -d)
echo "$d"
git rev-parse HEAD
git archive HEAD |tar xf - -C "$d"
cd "$d"
ln -s "$root/data/raw" data/
mkdir -p data/processed
ln -s "$root"/data/processed/{phase_2,phase_3,phase_4bcd} data/processed/
ln -s "$root/.venv" .venv
export CARGO_TARGET_DIR="$d/build" CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=9
bash scripts/phase_4ef/check.sh
echo 'Clean builds and tests completed'
