#!/usr/bin/env bash
set -euo pipefail
mkdir -p data/raw/phase_3
for id in PMC13304980 PMC13257483; do
 f=data/raw/phase_3/$id.xml
 if [[ ! -e $f ]]; then
  curl -fsS "https://pmc-oa-opendata.s3.amazonaws.com/$id.1/$id.1.xml" -o "$f.part"
  grep -q '<article' "$f.part"
  mv -n "$f.part" "$f"
 fi
 sha256sum "$f"
 name=$(grep -oE 'xlink:href="[^"]+.zip"' "$f"|cut -d'"' -f2)
 dest=data/raw/phase_3/$name
 if [[ ! -e $dest ]]; then
  curl -fsS "https://pmc-oa-opendata.s3.amazonaws.com/$id.1/$name" -o "$dest.part"
  unzip -tq "$dest.part"
  mv -n "$dest.part" "$dest"
 fi
 sha256sum "$dest"
done
