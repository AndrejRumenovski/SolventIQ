#!/bin/bash
set -euo pipefail
umask 077
base=data/raw/phase_4e
mkdir -p "$base"
while read -r name url;do
 [[ "$name" != */* && "$url" == https://* ]]
 [[ ! -e "$base/$name" ]] || continue
 part=$(mktemp "$base/XXXXXXXX.part")
 curl --max-time 240 --fail --silent --show-error --location --proto '=https' "$url" -o "$part" && mv -n "$part" "$base/$name" || echo "unavailable $name"
done < research/phase_4e/urls.tsv
