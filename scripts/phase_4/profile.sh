#!/bin/bash
set -euo pipefail
: "${B:?absolute executable path}"
w=$(mktemp -d)
echo 'rows,process_s,peak_kib,analysis_us,snapshot_us,export_us,output_bytes'
for n in 22 1000 5000 20000;do
 mkdir "$w/$n"
 awk -F, -v n=$n 'BEGIN{OFS=","} NR==1{print;next}{rows[NR-2]=$0}END{for(i=0;i<n;i++){ $0=rows[i%22];$1="r"(i+1);print }}' workbench/example/measurements.csv > "$w/source.csv"
 /usr/bin/time -o "$w/mem" -f '%e,%M' "$B" benchmark "$w/source.csv" "$w/$n" > "$w/times"
 echo "$n,$(cat "$w/mem"),$(awk '{for(i=2;i<5;i++){split($i,a,"=");printf "%s,",a[2]}}' "$w/times")$(du --apparent-size -sb "$w/$n"|cut -f1)"
done
