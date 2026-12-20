#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
base=data/raw/phase_2
ledger=research/phase_2/acquisition.tsv
echo -e 'local_path\tbytes\tsha256\tversion_or_id\trights\turl' >"$ledger"
while read -r path;do
 f=${path#$base/}
 id=${f%%/*};lic=metadata;url=
 case $f in
 [0-9]*.json) if [[ $f != */* ]];then id=${f%.json};url=https://zenodo.org/api/records/$id;fi;;
 PMC*-list.xml) id=${f%-list.xml};url="https://pmc-oa-opendata.s3.amazonaws.com/?list-type=2&prefix=$id.1/";;
 PMC*.xml) id=${f%.xml};lic="CC BY 4.0"
 url="https://www.ebi.ac.uk/europepmc/webservices/rest/$id/fullTextXML"
 if [[ $id == PMC12156870 || $id == PMC12655719 ]];then url="https://pmc-oa-opendata.s3.amazonaws.com/$id.1/$id.1.xml";fi;;
 PMC*/*) lic="CC BY 4.0 article, check supplement credits";url="https://pmc-oa-opendata.s3.amazonaws.com/$f";;
 epmc.json) url="https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=%28TITLE_ABS%3A%22solubility%22+AND+%22mole+fraction%22+AND+%22pure+solvents%22+AND+OPEN_ACCESS%3Ay+AND+LICENSE%3Acc-by+AND+FIRST_PDATE%3A%5B2025-01-01+TO+2026-12-20%5D%29&format=json&pageSize=1000";;
 *.tar.gz) if [[ $f != */* ]];then
 name=${f%%-*};id=${f#*-};id=${id%.tar.gz}
 repo=$(awk -v i="$id" '$2==i {print $1}' scripts/phase_2/sources.sh);[[ -n $repo ]]
 url="https://codeload.github.com/$repo/tar.gz/$id"
 lic=MIT; if [[ $name == StericX || $name == feos ]];then lic="MIT OR Apache-2.0 code, review parameters";fi
 fi;;
 esac
 if [[ -z $url ]];then
 url=$(jq -er --arg file "${f#*/}" '.files[]|select(.key==$file)|.links.self' "$base/$id.json")
 lic=$(jq -er '.metadata.license.id' "$base/$id.json")
 fi
 digest=$(sha256sum "$path"|cut -d' ' -f1)
 printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$path" "$(stat -c %s "$path")" "$digest" "$id" "$lic" "$url" >>"$ledger"
done < <(find "$base" -type f ! -name '.*' ! -name '*.part'|LC_ALL=C sort)
awk -F '\t' 'NR>1{print $3"  "$1}' "$ledger" >benchmarks/phase_2/acquired.sha256
awk -F '\t' 'NR>1{s+=$2} END{print NR-1,s}' "$ledger"
