#!/bin/bash
set -euo pipefail
umask 077
sha256sum --quiet -c benchmarks/phase_4e/solprop.sha256
w="$PWD/tmp/ef/sp"
if [[ ! -d $w/chemprop_solvation ]]; then
 mkdir -p "$w"
 for src in data/raw/phase_4e/*.tar.bz2;do
 tar xjf "$src" --no-same-owner -C "$w" --wildcards 'site-packages/*'
 done
 unzip -qo "$w"/site-packages/solv*.egg -d "$w"
 unzip -qo "$w"/site-packages/chem*.egg '*.py' -d "$w"
fi
export PYTHONHASHSEED=4219 MPLCONFIGDIR="$PWD/tmp/ef/mpl" PYTHONDONTWRITEBYTECODE=1 PYTHONPATH="$w:$PWD/tmp/ef/spdeps" TORCH_FORCE_WEIGHTS_ONLY_LOAD=1 OMP_NUM_THREADS=2 OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=2
/usr/bin/time -v tmp/phase2/competitor/bin/python scripts/phase_4ef/solprop.py
