#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/../../data/raw/phase_2"
if [[ ! -e epmc.json ]];then
 curl -fsSLG 'https://www.ebi.ac.uk/europepmc/webservices/rest/search' --data-urlencode 'query=(TITLE_ABS:"solubility" AND "mole fraction" AND "pure solvents" AND OPEN_ACCESS:y AND LICENSE:cc-by AND FIRST_PDATE:[2025-01-01 TO 2026-12-20])' --data-urlencode format=json --data-urlencode pageSize=1000 -o epmc.json
fi
for id in PMC13691287 PMC13801867 PMC13147324 PMC12156870 PMC12430001 PMC12655719 PMC13219517;do
 if [[ ! -s $id.xml ]];then
  url="https://www.ebi.ac.uk/europepmc/webservices/rest/$id/fullTextXML"
  if [[ $id == PMC12156870 || $id == PMC12655719 ]];then url="https://pmc-oa-opendata.s3.amazonaws.com/$id.1/$id.1.xml";fi
  curl -fsSL "$url" -o "$id.xml.part"; mv "$id.xml.part" "$id.xml"
 fi
 grep -q 'creativecommons.org/licenses/by/4.0' "$id.xml"
 if [[ ! -s $id-list.xml ]]; then curl -fsSL "https://pmc-oa-opendata.s3.amazonaws.com/?list-type=2&prefix=$id.1/" -o "$id-list.xml";fi
done
for idx in PMC*-list.xml; do
 sed 's@</Contents>@</Contents>\n@g' "$idx"|sed -nE 's@.*<Key>([^<]+)</Key>.*<ETag>\&quot;([a-z0-9-]+)\&quot;</ETag>.*<Size>([0-9]+)</Size>.*@\1 \2 \3@p'|while read -r key md size;do
  [[ $key =~ ^PMC[0-9]+\.1/[A-Za-z0-9_.-]+\.(pdf|xlsx|zip|json)$ ]] || continue
  mkdir -p "$(dirname "$key")"
  if [[ ! -e $key ]];then
   curl -fsSL --retry 2 -C - "https://pmc-oa-opendata.s3.amazonaws.com/$key" -o "$key.part"
   [[ $(stat -c %s "$key.part") == "$size" ]]
   [[ $md == *-* ]] || echo "$md  $key.part" | md5sum --status -c -
   mv -n "$key.part" "$key"
  fi
 done
done
