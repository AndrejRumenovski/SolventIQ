#!/bin/bash
set -euo pipefail
: "${OLD:?previous release}" "${B:?current release}"
w=$(mktemp -d)
echo "$w" >&2
echo 'rows,repeat,arm,wall_ns,user_s,system_s,peak_kib,in_blocks,out_blocks,analysis_us,snapshot_us,export_us,sha256'
for n in 22 1000 5000 20000;do
 awk -F, -v n=$n 'BEGIN{OFS=","} NR==1{print;next}{rows[NR-2]=$0}END{for(i=0;i<n;i++){ $0=rows[i%22];$1="r"(i+1);print }}' workbench/example/measurements.csv > "$w/source.csv"
 digest=$(sha256sum "$w/source.csv"|cut -d' ' -f1)
 for k in {0..9}; do
 arms=(old new)
 if (( k%2 ));then arms=(new old);fi
 for a in "${arms[@]}";do
 exe=$OLD; if [[ "$a" == new ]];then exe=$B;fi
 dir="$w/$n-$k-$a"; mkdir "$dir"
 start=$(date +%s%N)
 /usr/bin/time -o "$w/rss" -f '%U,%S,%M,%I,%O' "$exe" benchmark "$w/source.csv" "$dir" >"$w/t"
 elapsed=$(( $(date +%s%N) - start ))
 echo "$n,$k,$a,$elapsed,$(cat "$w/rss"),$(awk '{for(i=2;i<5;i++){split($i,a,"=");printf "%s,",a[2]}}' "$w/t")$digest"
 done
 done
done
.venv/bin/python scripts/phase_4bcd/equivalence.py "$w" >&2
