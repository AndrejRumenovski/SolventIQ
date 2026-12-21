#!/usr/bin/env bash
set -euo pipefail
root=$PWD
bin=${CARGO_TARGET_DIR:-$PWD/target/p3}/release
mkdir -p tmp/phase_3
tmp=$(mktemp -d "$root/tmp/phase_3/profile.XXXXXX")
cd "$tmp"
mkdir -p data/processed benchmarks/phase_3
for f in research data/raw benchmarks/phase_2 benchmarks/frozen_protocols data/processed/phase_2;do ln -s "$root/$f" "$f";done
echo 'task,threads,workflows,wall_s,user_s,sys_s,max_rss_kib'
for n in 1 2 6;do
 RAYON_NUM_THREADS=$n /usr/bin/time -a -o metrics -f "rank,$n,1,%e,%U,%S,%M" "$bin/solventiq-study" rank
 grep -E 'panels.(csv|json)' "$root/benchmarks/phase_3/results.sha256" | sha256sum --quiet -c -
done
d="$root/experiments/phase_3/demo"
export d bin
/usr/bin/time -a -o metrics -f "demo,1,50,%e,%U,%S,%M" bash -ec 'for i in {1..50};do "$bin/solventiq-review" "$d/config.json" "$d/measurements.csv" "$i.json" >/dev/null;done'
for i in {1..50};do cmp "$d/expected.json" "$i.json";done
cat metrics
