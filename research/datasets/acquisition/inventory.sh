#!/usr/bin/env bash
set -euo pipefail
d=research/datasets/acquisition
jq -Rr 'split("|")|@csv' "$d/records.psv" > "$d/dataset_catalog.csv"
tail -n +2 "$d/records.psv" | while IFS='|' read -r id title version state rights url purpose; do
  printf '# %s\n\n[%s](%s) · %s · %s\n\n%s\n\nFile keys in acquisition_manifest.json match record `%s`.\n' "$title" "$version" "$url" "$state" "$rights" "$purpose" "$id" > "$d/dataset_cards/$id.md"
done
{
  for id in 22648301 18660057 5970538; do
    jq -er '(.id|tostring) as $id|.files[]|[$id,("data/raw/"+$id+"/"+.key),.links.self,.checksum]|@tsv' "data/metadata/$id.json"
  done
  printf 'nist\tdata/raw/nist/ThermoML.v2020-09-30.tgz\thttps://data.nist.gov/od/ds/mds2-2422/ThermoML.v2020-09-30.tgz\tsha256:%s\n' "$(cat data/raw/nist/*.tgz.sha256)"
  cat "$d/extras.tsv"
} | while IFS=$'\t' read -r id path url hash; do
  sha=$(sha256sum "$path" | cut -d" " -f1)
  if [[ $hash == md5:* ]]; then
    test "$hash" = "md5:$(md5sum "$path" | cut -d" " -f1)"
  else
    test "$hash" = "sha256:$sha"
  fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$path" "$url" "$hash" "$sha" "$(stat -c%s "$path")"
done | jq -Rn --rawfile records "$d/records.psv" '($records|split("\n")|map(split("|")|select(length>1)|{key:.[0],value:{version:.[2],license:.[4],source:.[5]}})|from_entries) as $r|[inputs|split("\t")|{id:.[0],path:.[1],url:.[2],expected:.[3],sha256:.[4],bytes:(.[5]|tonumber)}+$r[.[0]]]' > "$d/acquisition_manifest.json"
