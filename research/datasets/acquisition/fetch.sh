#!/usr/bin/env bash
# Run from workspace root. Only extra records are fetched here.
set -euo pipefail
base=research/datasets/acquisition
mkdir -p data/raw/extra
df -h data/raw
exec 9>data/raw/extra/.fetch.lock
flock -n 9 || exit 3
validate() {
  local path=$1 digest=$2
  case "${digest%%:*}" in
    sha256) printf '%s  %s\n' "${digest#*:}" "$path" | sha256sum --check --status ;;
    md5) printf '%s  %s\n' "${digest#*:}" "$path" | md5sum --check --status ;;
    *) return 1 ;;
  esac
}
failed=0
while IFS=$'\t' read -r record path url digest; do
  [[ $path == data/raw/extra/* && $path != *..* && $url == https://* ]] || exit 2
  mkdir -p "$(dirname "$path")"
  if [[ ! -f $path ]]; then
    if ! curl --fail --location --silent --show-error --retry 4 --continue-at - "$url" -o "$path.part"; then
      echo "Could not resume $url; retained any partial" >&2; failed=1; continue
    fi
    validate "$path.part" "$digest" || { echo "Unverified download at $path.part" >&2; exit 5; }
    mv -n "$path.part" "$path"
  fi
  validate "$path" "$digest" || { echo "Existing file mismatch: $path" >&2; exit 6; }
  echo "Verified $path"
done < "$base/extras.tsv"
exit "$failed"
