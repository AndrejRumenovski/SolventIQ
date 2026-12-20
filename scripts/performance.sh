#!/usr/bin/env bash
set -euo pipefail
mkdir -p research/performance
cargo build --release --locked -p solventiq-cli
out=research/performance/runtime.csv
echo 'program,threads_requested,repeat,wall_s,user_s,sys_s,peak_rss_kib' > "$out"
run_profile(){
 local tag=$1 threads=$2
 shift 2
 for trial in 1 2 3;do
  RAYON_NUM_THREADS="$threads" /usr/bin/time -a -o "$out" -f "$tag,$threads,$trial,%e,%U,%S,%M" "$@" >/dev/null
 done
}
for i in 1 4 12; do
 run_profile transfer "$i" target/release/transfer identified
 sha256sum experiments/transfer/identified/{predictions.csv,results.json} > "research/performance/threads-$i.sha256"
 cmp research/performance/threads-{1,$i}.sha256
done
run_profile solprop 1 target/release/solprop
run_profile stress 1 target/release/challenge identified
run_profile estimate_x100 1 bash -ec 'for i in {1..100};do target/release/estimate 280 300 0.01 320 0.02;done'
{ rustc -Vv; cargo -V; lscpu | grep -E 'Model name|Architecture|Thread|Core|Socket'; } > research/performance/environment.txt
