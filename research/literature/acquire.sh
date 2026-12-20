#!/usr/bin/env bash
set -euo pipefail
base=data/raw/literature
mkdir -p "$base"
df -h "$base"
exec 8>"$base/.lock"
flock -n 8
get(){
 local file=$base/$1 src=$2 hash=${3:-} bytes=${4:-}
 mkdir -p "$(dirname "$file")"
 if [[ ! -e $file ]]; then
  curl --fail -sSL --retry 3 -C - "$src" -o "$file.part"
  [[ -z $hash ]] || echo "$hash  $file.part" | md5sum -c --quiet -
  [[ -z $bytes || $(stat -c %s "$file.part") -eq $bytes ]]
  mv "$file.part" "$file"
 fi
 [[ -z $hash ]] || echo "$hash  $file" | md5sum -c --quiet -
 [[ -z $bytes || $(stat -c %s "$file") -eq $bytes ]]
}
get 8123927.json https://api.figshare.com/v2/articles/8123927
get 15142610.pdf https://ndownloader.figshare.com/files/15142610 3dc6292cd36da88131985e76c10d58bb 249725
if [[ ! -s $base/epmc.json ]]; then
 curl -sfLG 'https://www.ebi.ac.uk/europepmc/webservices/rest/search' --data-urlencode 'query=(TITLE_ABS:"mole fraction" AND TITLE_ABS:"solubility" AND (TITLE_ABS:"pure solvents" OR TITLE_ABS:"ethanol") AND OPEN_ACCESS:y AND LICENSE:cc-by)' --data-urlencode 'format=json' --data-urlencode 'pageSize=100' --data-urlencode 'resultType=core' -o "$base/epmc.json"
fi
pids=()
for id in PMC12980224 PMC8196874 PMC9268579 PMC13074312 PMC13470819 PMC8879539 PMC7696640 PMC6767300; do
 (
 get "$id-list.xml" "https://pmc-oa-opendata.s3.amazonaws.com/?list-type=2&prefix=$id."
 while read -r key hash bytes; do
  [[ $key == "$id.1/"* && "$key" != *".."* ]]
  get "$key" "https://pmc-oa-opendata.s3.amazonaws.com/$key" "$hash" "$bytes"
 done < <(sed 's@</Contents>@</Contents>\n@g' "$base/$id-list.xml" | sed -nE 's@.*<Key>([^<]+)</Key>.*<ETag>\&quot;([a-z0-9]+)\&quot;</ETag>.*<Size>([0-9]+)</Size>.*@\1 \2 \3@p' | grep -E '\.(xml|json|pdf|zip) ')
 ) &
 pids+=($!)
done
for pid in "${pids[@]}";do wait "$pid";done
# Multipart S3 ETags are not MD5. Use article JSON digests for these two PDFs.
for id in PMC8196874.1 PMC9268579.1; do
 hash=$(jq -r '.pdf_url|split("md5=")[1]' "$base/$id/$id.json")
 get "$id/$id.pdf" "https://pmc-oa-opendata.s3.amazonaws.com/$id/$id.pdf" "$hash"
done
for id in acsomega.6c04286.s001 acsomega.5c10953.s001;do
 get "$id.json" "https://api.figshare.com/v2/articles?doi=10.1021/$id"
 f=$(jq -r '.[0].id' "$base/$id.json")
 get "$f.json" "https://api.figshare.com/v2/articles/$f"
done
for f in 32579390 35315688 9762773 20054773;do get "$f.json" "https://api.figshare.com/v2/articles/$f";done
if test -s research/literature/raw.sha256;then sha256sum --quiet -c research/literature/raw.sha256;fi
