#!/bin/bash
set -euo pipefail
out=data/raw/phase_4bcd
mkdir -p "$out"
get(){
 local file="$out/$1" url=$2
 if [[ ! -e "$file" ]];then
 local tmp
 tmp=$(mktemp "$out/tmp.XXXXXXXX.part")
 curl --max-time 180 -fsSL "$url" -o "$tmp" && ln "$tmp" "$file" && unlink "$tmp"
 fi
 printf '%s\t%s\n' "$1" "$url"
}
for item in 'leeds.html https://archive.researchdata.leeds.ac.uk/1075/' 'leeds.txt https://archive.researchdata.leeds.ac.uk/1075/2/readme-Jackson-etal-2023.txt' 'leeds.xlsx https://archive.researchdata.leeds.ac.uk/1075/1/Data_for_Alkane_Crystallisation.xlsx' 'mendeley.html https://data.mendeley.com/datasets/g686s23sy5/1' 'files.json https://data.mendeley.com/public-api/datasets/g686s23sy5/files?folder_id=root&version=1' 'wax.json https://zenodo.org/api/records/15255508' 'solv.json https://zenodo.org/api/records/15604045' 'des.json https://zenodo.org/api/records/20609958' 'pure.xml https://www.ebi.ac.uk/europepmc/webservices/rest/PMC13103789/fullTextXML' 'para.xml https://www.ebi.ac.uk/europepmc/webservices/rest/PMC13691287/fullTextXML';do
 get "${item%% *}" "${item#* }"
done
while IFS=$'\t' read -r name url md5;do
 case "$name" in *comma*|*models.zip|notebooks.zip) continue;; esac
 [[ "$name" != */* ]]
 get "$name" "$url"
 if [[ -f "$out/$name" ]];then
 echo "${md5#md5:}  $out/$name"|md5sum --quiet -c -
 fi
done < <(jq -r '.files[]|[.key,.links.self,.checksum]|@tsv' "$out"/{wax,solv,des}.json)
