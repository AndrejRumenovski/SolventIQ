#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
base=data/raw/phase_2
mkdir -p "$base"
df -h "$base"
exec 9>"$base/.lock"
flock 9
fetch() {
 local dst=$1 url=$2 md=$3 n=$4
 if [[ ! -e $dst ]];then
  curl -fLsS --retry 2 -C - "$url" -o "$dst.part"
  [[ $(stat -c %s "$dst.part") == "$n" ]]
  echo "$md  $dst.part" | md5sum --status -c -
  mv -n "$dst.part" "$dst"
 fi
 echo "$md  $dst"|md5sum -c -
}
for id in 20816635 21813316 10804252 22206951 20672192 13943074 6984601;do
 meta=$base/$id.json
 if [[ ! -f $meta ]];then curl -fsSL --retry 2 https://zenodo.org/api/records/$id -o "$meta.part";mv "$meta.part" "$meta";fi
 jq -e ".id==$id" "$meta" >/dev/null
 if ! jq -e '.metadata.access_right=="open" and (.metadata.license.id=="cc-by-4.0" or (.id==13943074 and .metadata.license.id=="mit-license"))' "$meta" >/dev/null;then echo "metadata only $id";continue;fi
 mkdir -p "$base/$id"
 while IFS=$'\t' read -r f url md n;do
 [[ $f =~ ^[a-zA-Z0-9._-]+$ && $url == "https://zenodo.org/api/records/$id/files/$f/content" ]]
 fetch "$base/$id/$f" "$url" "${md#md5:}" "$n"
 done < <(jq -r '.files[]|[.key,.links.self,.checksum,.size]|@tsv' "$meta")
done
