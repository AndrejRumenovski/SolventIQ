#!/bin/bash
set -euo pipefail
dest=${1:?empty results directory}
mkdir "$dest"
rustc --edition 2021 -O research/phase_2/bitmako.rs -o "$dest/bit"
rustc --edition 2021 -O research/phase_2/gpu.rs -o "$dest/gpu"
for engine in bit gpu;do
 for i in {1..5};do /usr/bin/time -f '%e,%U,%S,%M' "$dest/$engine";done 2>"$dest/$engine.log" | awk 'NR==1||NR%2==0' > "$dest/$engine.csv"
done
