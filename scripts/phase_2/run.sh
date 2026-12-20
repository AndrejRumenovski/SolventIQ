#!/usr/bin/env bash
# From repository root, with archive, reference structures, geometry and NIST prepared.
set -euo pipefail
cd "$(dirname "$0")/../.."
export CARGO_TARGET_DIR="$PWD/target/campaign" RAYON_NUM_THREADS=6
cargo build --release --locked --manifest-path experiments/phase_2/Cargo.toml
bin="$CARGO_TARGET_DIR/release/solventiq-campaign"
mkdir -p tmp/phase2
for mode in "$@";do
 case $mode in prepare|dev|final) ;; *)exit 2;;esac
 log=tmp/phase2/$mode-run.log
 if [[ -e $log ]]; then mv "$log" "$log.$(date +%s%N)";fi
 if [[ $mode = prepare ]];then "$bin" prepare;continue;fi
 for task in graph model few mix temperature decision;do
   echo "$task" | tee -a "$log"
   /usr/bin/time -f "$task,%e,%U,%S,%P,%M" "$bin" "$mode" "$task" 2>>"$log"
 done
done
