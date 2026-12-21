#!/bin/bash
set -euo pipefail
umask 077
sha256sum --quiet -c benchmarks/phase_4e/acquired.sha256
echo '96883a7d6d6e4583d873a01e1d68dcbb  data/raw/phase_4e/bnn.zip' | md5sum --quiet -c -
mkdir -p data/processed/phase_4e/bnn
for s in acetone benzene ethanol water;do unzip -p data/raw/phase_4e/bnn.zip "*${s}_solubility_data.csv" > "data/processed/phase_4e/bnn/$s.csv";done
bash scripts/phase_4ef/run.sh intake
