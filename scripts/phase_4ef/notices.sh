#!/bin/bash
# Fetch only license documents at Cargo's pinned source revisions.
set -euo pipefail
umask 077
dir=data/raw/phase_4e/notices
mkdir -p "$dir"
cut -d' ' -f2- research/phase_4e/notice-sources.txt |sort -u|while read -r component rev; do
 for doc in LICENSE-MIT LICENSE-APACHE LICENSE LICENSE-MIT.txt LICENSE-APACHE.txt; do
  dest="$dir/$rev-$doc"
  url="https://raw.githubusercontent.com/$component/$rev/$doc"
  if [[ ! -s "$dest" ]];then
   part=$(mktemp "$dir/XXXXXXXX.part")
   curl -fsL --proto '=https' --max-time 15 "$url" -o "$part" && mv "$part" "$dest" || continue
  fi
  echo "$dest $url"
  if [[ "$doc" == LICENSE || "$doc" == LICENSE-APACHE ]];then break;fi
 done
done
