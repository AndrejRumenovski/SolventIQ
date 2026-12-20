#!/usr/bin/env bash
# Acquisitions are separate and idempotent. Check every permitted source even if one server fails.
set -eu
cd "$(dirname "$0")/.."
failure=0
for script in scripts/acquire.sh scripts/solubench.sh research/thermophysical/acquire.sh research/datasets/acquisition/fetch.sh research/literature/acquire.sh; do
 bash "$script" || { echo "Incomplete $script" >&2; failure=1; }
done
jq -r '.[] | .sha256+"  "+.path' data/manifests/acquisition_manifest.json | sha256sum --quiet -c - || failure=1
exit "$failure"
