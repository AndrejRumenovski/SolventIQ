#!/bin/bash
set -euo pipefail
umask 077
: "${B:?set B to the release build}"
dst=${1:-target/phase_4bcd}
mkdir -p "$dst"
base=SolventIQ-Workbench
p="$dst/$base"
mkdir "$p"
install -m755 "$B" "$p/solventiq-workbench"
mkdir "$p/example" "$p/example/review"
cp workbench/example/{measurements.csv,config.json} "$p/example/"
"$B" demo "$p/example/review"
cp reports/phase_4/{USER_MANUAL,TROUBLESHOOTING,THIRD_PARTY_NOTICES}.md "$p"
cp reports/phase_4bcd/{INSTALLATION_GUIDE,USER_GUIDE,SCIENTIFIC_CALCULATIONS}.md "$p"
cp research/phase_4bcd/dependencies.csv "$p"
mkdir "$p/notices"
cargo metadata --locked --manifest-path workbench/Cargo.toml --format-version 1 --filter-platform x86_64-unknown-linux-gnu | jq -r '.packages[]|select(.source!=null)|[.name,.version,.manifest_path]|@tsv' |while IFS=$'\t' read -r name ver path;do
 if grep -qF "\"$name\",\"$ver\"," "$p/dependencies.csv";then
  item=$name-$ver
  mkdir "$p/notices/$item"
  find "$(dirname "$path")" -maxdepth 2 -type f \( -iname 'license*' -o -iname 'licence*' -o -iname 'COPYING*' -o -iname 'NOTICE*' -o -iname 'OFL*' \) -exec cp {} "$p/notices/$item/" \;
  if ! find "$p/notices/$item" -type f|grep -q .;then echo "$item" >> "$p/notices/unresolved.txt";fi
 fi
done
(cd "$p"; find . -type f ! -name SHA256SUMS -print0|LC_ALL=C sort -z|xargs -0 sha256sum > SHA256SUMS; sha256sum --quiet -c SHA256SUMS)
(cd "$dst"; tar --owner=0 --group=0 --sort=name --mtime='2026-12-21 00:00Z' -czf "$base-linux-x86_64.tar.gz" "$base";sha256sum "$base-linux-x86_64.tar.gz" >package.sha256)
