#!/usr/bin/env bash
# Build fetch list from inspected source metadata during discovery. For replay use fetch.sh.
set -euo pipefail
cd data/raw/extra
for id in 14771033 18624099; do
  jq -er 'select(.metadata.license.id=="cc-by-4.0")|(.id|tostring) as $id|.files[]|[$id,("data/raw/extra/"+$id+"/"+.key),.links.self,.checksum]|@tsv' "$id.json"
done
for id in j6b8krv99j 35zpyyk6nz tdncddf88n g686s23sy5; do
  jq -er 'select(.data_licence.short_name=="CC BY 4.0")|.id as $id|.files[]|[$id,("data/raw/extra/"+$id+"/"+.filename),.content_details.download_url,("sha256:"+.content_details.sha256_hash)]|@tsv' "$id.json"
done
add() { printf '%s\tdata/raw/extra/%s\t%s\tsha256:%s\n' "$1" "$2" "$3" "$(sha256sum "$2"|cut -d' ' -f1)"; }
add aqsol curated-solubility-dataset.csv https://dataverse.harvard.edu/api/access/datafile/3407241?format=original
add aqsol curated-solubility-dataset.tab https://dataverse.harvard.edu/api/access/datafile/3407241
add freesolv freesolv.tar.gz https://codeload.github.com/MobleyLab/FreeSolv/tar.gz/6c7d19b4b565537365ffd22006aa2cd4643200c6
