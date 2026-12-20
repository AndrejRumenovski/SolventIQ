#!/usr/bin/env bash
# Re-inventory resolved packages without changing any lockfile.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=research/intellectual_property
probe=research/thermodynamics/engine/feos_probe
tmp=$(mktemp -d)
trap 'rm "$tmp"/*.json; rmdir "$tmp"' EXIT
for scope in root feos literature; do
  file=Cargo.toml
  [[ $scope != literature ]] || file="research/literature/Cargo.toml"
  [[ $scope != feos ]] || file="$probe/Cargo.toml"
  cargo metadata --locked --format-version 1 --manifest-path "$file" > "$tmp/$scope.json"
done
jq -rs '
 def catalog($scope):
   . as $o | .workspace_members as $w | 
   [.resolve.nodes[] | select(.id as $id | $w | index($id)) | .deps[] | .pkg] | unique as $direct |
   $o.packages[] | . as $p |
   [$scope,.name,.version,(if (.id as $id|$w|index($id)) then "own" elif (.id as $id|$direct|index($id)) then "direct" else "transitive" end),
     (.license // (if .source == null then "local-no-license-selected" else "MANUAL" end)),
     (.license_file // "" | split("/") | last // ""),
     (.repository // ""), (if .source then "https://crates.io/crates/"+.name+"/"+.version else "" end),
     (.source // "workspace"), 
     (if .source==null then "decide distribution rights"
      elif .license==null then "manual review"
      elif (.license | contains(" AND ")) then "satisfy conjunction and document choices"
      elif (.license | contains("/")) then "confirm legacy expression from upstream text"
      elif (.license | contains(" OR ")) then "document selected terms"
      else "verify text and notices" end)];
  ["build","crate","version","edge","declared_license","license_file","repository","record","source","review"],
  ([ (.[0]|catalog("root")), (.[1]|catalog("feos")), (.[2]|catalog("literature")) ]|sort|.[]) | @csv
 ' "$tmp/root.json" "$tmp/feos.json" "$tmp/literature.json" > "$out/LICENSE_INVENTORY.csv"
jq -s '
 [.[].packages[] | select(.source != null)] | unique_by(.id) as $packages |
 {resolved_third_party_by_build:length,unique_external_packages:($packages|length),
  missing_license_expression:[$packages[]|select(.license==null)|.name],
  conjunctions:[$packages[]|select((.license // "") | contains(" AND "))|{name,version,license}],
  legacy:[$packages[]|select((.license // "") | contains("/"))|.name],
  copyleft_option:[$packages[]|select((.license // "") | test("GPL|MPL|EUPL"))|{name,version,license}]}' "$tmp/root.json" "$tmp/feos.json" "$tmp/literature.json" > "$out/license_summary.json"
sha256sum Cargo.lock research/literature/Cargo.lock "$probe/Cargo.lock" > "$out/locks.sha256"
# Delivered license materials can differ from the manifest. Identify missing text at archive root.
jq -r '.packages[] | select(.source != null) | [.name,.version,.manifest_path]|@tsv' "$tmp"/*.json |sort -u | while IFS=$'\t' read -r name ver manifest; do
  files=$(find "$(dirname "$manifest")" -maxdepth 1 -type f \( -iname 'licen*' -o -iname 'copying*' -o -iname 'notice*' -o -iname 'copyright*' -o -iname 'unlicense*' \) -printf '%f\n' | sort |paste -sd'|' -)
  printf '%s\t%s\t%s\n' "$name" "$ver" "${files:-MANUAL}"
done > "$out/package_notices.tsv"
cat "$out/license_summary.json"
