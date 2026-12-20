#!/usr/bin/env bash
# Run from any directory. Retain partial downloads and never overwrite a complete original.
set -euo pipefail
cd "$(dirname "$0")/../.."
here=research/thermophysical
mkdir -p data/raw/{nist,thermophysical}
df -h data/raw
exec 9>data/raw/thermophysical/.lock
flock -n 9
fetch() {
 local path=$1 url=$2 algo=$3 checksum=$4 bytes=$5
 if [[ ! -e "$path" ]]; then
  curl -fsSL -C - --retry 3 "$url" -o "$path.part"
  test "$(stat -c%s "$path.part")" = "$bytes"
  echo "$checksum  $path.part" | "${algo}sum" -c -
  mv -n "$path.part" "$path"
 fi
 test "$(stat -c%s "$path")" = "$bytes"
 echo "$checksum  $path" | "${algo}sum" -c -
}
base=https://data.nist.gov/od/ds/mds2-2422
while read -r name bytes digest; do
 fetch "data/raw/nist/$name" "$base/$name" sha256 "$digest" "$bytes"
done <<'NIST'
ThermoML.v2020-09-30.tgz.sha256 64 281cbc7ebe580e1cadd918a736dbe9be32ad321bc7296e994ad5541f56bc5060
ThermoML.xsd.sha256 64 71f0a21fa2d96f978a51ca23ffdf6aa108133fe11028bc39f45d6b8a62901792
ThermoML.v2020-09-30.tgz 189433115 231161b5e443dc1ae0e5da8429d86a88474cb722016e5b790817bb31c58d7ec2
ThermoML.xsd 128779 5c9945ce07c2a0c4d7bd249ba4d1f76b4a37eba0b872f1f1f6656b4df247ab89
NIST
for id in 16275416 20640835; do
 meta="$here/$id.json"
 if [[ ! -s "$meta" ]]; then
  curl -fsSL --retry 3 "https://zenodo.org/api/records/$id" -o "$meta.part"
  jq -e ".id == $id" "$meta.part" >/dev/null
  mv -n "$meta.part" "$meta"
 fi
 jq -e ".id == $id and .metadata.license.id == \"cc-by-4.0\" and (.files|length > 0)" "$meta" >/dev/null
 mkdir -p "data/raw/thermophysical/$id"
 while IFS=$'\t' read -r name bytes md5 url; do
  [[ $name =~ ^[a-zA-Z0-9._\ -]+$ && $url == "https://zenodo.org/api/records/$id/files/${name// /%20}/content" ]]
  fetch "data/raw/thermophysical/$id/$name" "$url" md5 "${md5#md5:}" "$bytes"
 done < <(jq -r '.files[]|[.key,.size,.checksum,.links.self]|@tsv' "$meta")
done
sha256sum data/raw/nist/ThermoML.* data/raw/thermophysical/{16275416,20640835}/* > "$here/raw.sha256"
