#!/usr/bin/env bash
set -euo pipefail
base=data/raw/literature
{
 echo 'path,source_url,bytes,sha256,rights_or_action'
 while read -r hash f; do
  tail=${f#"$base/"}
  action="metadata"
  case "$tail" in
   */*) url="https://pmc-oa-opendata.s3.amazonaws.com/$tail"
    case "$tail" in
     */ao*) action="EXCLUDE supplement CC BY-NC 4.0";;
     */molecules*) action="hold supplementary material for rights and data review";;
     *.json) action="metadata";;
     *) action="CC BY 4.0 parent article";;
    esac;;
   *-list.xml) url="https://pmc-oa-opendata.s3.amazonaws.com/?list-type=2&prefix=${tail%-list.xml}.";;
   epmc.json) url='https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=%28TITLE_ABS%3A%22mole%20fraction%22%20AND%20TITLE_ABS%3A%22solubility%22%20AND%20%28TITLE_ABS%3A%22pure%20solvents%22%20OR%20TITLE_ABS%3A%22ethanol%22%29%20AND%20OPEN_ACCESS%3Ay%20AND%20LICENSE%3Acc-by%29&format=json&pageSize=100&resultType=core';;
   15142610.pdf) url='https://ndownloader.figshare.com/files/15142610';action='CC BY 4.0 no direct table';;
   acsomega*) url="https://api.figshare.com/v2/articles?doi=10.1021/${tail%.json}";;
   *.json) url="https://api.figshare.com/v2/articles/${tail%.json}";;
  esac
  echo "$f,$url,$(stat -c %s "$f"),$hash,$action"
 done < research/literature/raw.sha256
} > research/literature/article_manifest.csv
