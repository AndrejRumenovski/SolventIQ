#!/usr/bin/env bash
# Reproduce authors' task generation in an isolated working directory. No model API.
set -eu
sha256sum -c data/manifests/{solubench,15094979-BigSolDBv2.0.csv,18660057-MixtureSolDB.csv}.sha256
root=$PWD
dir=data/processed/solubench
mkdir -p "$dir/data"
unzip -p data/raw/solubench/4ea06a4ef87859c52117cc4afee382402e82584c.zip '*/task_generation.py' > "$dir/task_generation.py"
ln -sfn "$root/data/raw/15094979/BigSolDBv2.0.csv" "$dir/BigSolDBv2.0.csv"
ln -sfn "$root/data/raw/18660057/MixtureSolDB.csv" "$dir/MixtureSolDB.csv"
cd "$dir"
"$root/.venv/bin/python" -I -c 'import numpy,pandas;print(numpy.__version__,pandas.__version__)'
"$root/.venv/bin/python" -I task_generation.py
