#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p tmp/phase2
work="$(mktemp -d "$PWD/tmp/phase2/baseline.XXXXXX")"
git archive 317d2217ce9bfb16f91c081ca210977bbe353d08 | tar -xC "$work"
ln -s "$PWD/data/raw" "$work/data/raw"
ln -s "$PWD/.venv" "$work/.venv"
ln -s "$PWD/target" "$work/target"
echo "$work"
cd "$work"
bash scripts/replay.sh > replay.log 2>&1 || { tail -30 replay.log; exit 1; }
tail -1 replay.log
bash scripts/check.sh
