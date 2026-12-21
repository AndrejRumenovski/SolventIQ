#!/bin/bash
set -euo pipefail
umask 077
: "${B:?set B to the release build}"
dst=${1:-target/phase_4ef}
mkdir -p "$dst"
base=SolventIQ-Workbench
p="$dst/$base"
mkdir "$p"
install -m755 "$B" "$p/solventiq-workbench"
mkdir "$p/example"
cp workbench/example/{measurements.csv,config.json} "$p/example/"
cp reports/phase_4/{USER_MANUAL,TROUBLESHOOTING,THIRD_PARTY_NOTICES}.md "$p"
cp reports/phase_4f/{INSTALLATION_GUIDE,USER_GUIDE,SCIENTIFIC_CALCULATIONS,NOTICES}.md "$p"
cp research/phase_4e/dependencies.csv "$p"
mkdir "$p/notices"
sha256sum --quiet -c benchmarks/phase_4e/notices.sha256
cp research/phase_4e/{notice-sources.txt,notice-urls.txt} "$p/notices"
: > "$p/notices/unresolved.txt"
cargo metadata --locked --manifest-path workbench/Cargo.toml --format-version 1 --filter-platform x86_64-unknown-linux-gnu | jq -r '.packages[]|select(.source!=null)|[.name,.version,.manifest_path]|@tsv' |while IFS=$'\t' read -r name ver path;do
 if grep -qF "\"$name\",\"$ver\"," "$p/dependencies.csv";then
  item=$name-$ver
  mkdir "$p/notices/$item"
  find "$(dirname "$path")" -maxdepth 2 -type f \( -iname 'license*' -o -iname 'licence*' -o -iname 'COPYING*' -o -iname 'NOTICE*' -o -iname 'OFL*' \) -exec cp {} "$p/notices/$item/" \;
  rev=$(awk -v item="$item" '$1==item {print $3}' research/phase_4e/notice-sources.txt)
  if [[ -n "$rev" ]]; then
   for file in data/raw/phase_4e/notices/"$rev"-LICENSE*; do install -m600 "$file" "$p/notices/$item/$(basename "$file")";done
  fi
  if ! find "$p/notices/$item" -type f|grep -q .;then echo "$item" >> "$p/notices/unresolved.txt";fi
 fi
done
test ! -s "$p/notices/unresolved.txt"
(cd "$p"; find . -type f ! -name SHA256SUMS -print0|LC_ALL=C sort -z|xargs -0 sha256sum > SHA256SUMS; sha256sum --quiet -c SHA256SUMS)
(cd "$dst"; tar --owner=0 --group=0 --sort=name --mtime='2026-12-21 00:00Z' -czf "$base-linux-x86_64.tar.gz" "$base";sha256sum "$base-linux-x86_64.tar.gz" >package.sha256)
