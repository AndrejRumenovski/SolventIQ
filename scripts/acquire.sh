#!/usr/bin/env bash
# POSIX files on a mounted workspace. Atomic promotion only after size and publisher hash agree.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p data/{metadata,manifests,raw}
df -h data/raw
exec 8>data/raw/.acquire.lock
flock -n 8 || { echo "Acquisition already active" >&2; exit 1; }
fetch() {
 local id=$1 name=$2 bytes=$3 md5=$4 url=$5 path="data/raw/$1/$2"
 if [[ $name == BigSolDBv2.0_densities.csv && ! -e $path && -f data/raw/22648301/BigSolDBv2.2_densities.csv ]] && echo "$md5  data/raw/22648301/BigSolDBv2.2_densities.csv" | md5sum -c --status -; then cp -n data/raw/22648301/BigSolDBv2.2_densities.csv "$path"; fi
 if ! test -e "$path"; then
  for src in "$url" "https://zenodo.org/records/$id/files/$name?download=1"; do
   curl -fLsS --retry 3 --retry-delay 3 -C - "$src" -o "$path.part" || continue
   if [[ $(stat -c %s "$path.part") == "$bytes" && $(md5sum "$path.part" | cut -d' ' -f1) == "$md5" ]]; then
    mv -n "$path.part" "$path"
    break
   fi
   echo "Integrity error on $path.part" >&2; return 1
  done
 fi
 [[ $(stat -c %s "$path") == "$bytes" ]] || return 1
 echo "$md5  $path" | md5sum -c - || return 1
 sha256sum "$path" > "data/manifests/$id-$name.sha256"
}
pids=()
for id in 22648301 18660057 5970538 15094979; do
 meta=data/metadata/$id.json
 if [[ ! -s $meta ]]; then
   curl -fsSL --retry 3 "https://zenodo.org/api/records/$id" -o "$meta.part"
   jq -e ".id == $id" "$meta.part" >/dev/null && mv "$meta.part" "$meta"
 fi
 jq -e ".id == $id and .metadata.license.id == \"cc-by-4.0\" and (.files|length > 0)" "$meta" >/dev/null
 mkdir -p "data/raw/$id"
 while IFS=$'\t' read -r name bytes md5 url; do
  [[ $name =~ ^[a-zA-Z0-9._-]+$ && $url == "https://zenodo.org/api/records/$id/files/$name/content" ]]
  fetch "$id" "$name" "$bytes" "${md5#md5:}" "$url" &
  pids+=($!)
 done < <(jq -r '.files[]|[.key,.size,.checksum,.links.self]|@tsv' "$meta")
done
failed=0
for pid in "${pids[@]}"; do wait "$pid" || failed=1; done
exit "$failed"
