#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/../.."
mkdir -p data/raw/phase_2/mendeley
while IFS=$'\t' read -r rec path url digest;do
 dst="data/raw/phase_2/mendeley/$rec/$(basename "$path")"
 mkdir -p "$(dirname "$dst")"
 if [[ ! -e $dst ]];then
 code=$(curl -LsSf -C - "$url" -o "$dst.part" -w '%{http_code}') || { echo "$rec $code $url";continue; }
 echo "${digest#sha256:}  $dst.part"|sha256sum --status -c -
 mv -n "$dst.part" "$dst"
 fi
 echo "$rec verified $url"
done <research/datasets/acquisition/blocked.tsv
