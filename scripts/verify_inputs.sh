#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
jq -r '.[] | .sha256+"  "+.path' data/manifests/acquisition_manifest.json | sha256sum --quiet -c -
sha256sum --quiet -c data/manifests/{15094979-*,18660057-*,22648301-*,5970538-*,solubench}.sha256
sha256sum --quiet -c research/thermophysical/raw.sha256
sha256sum --quiet -c benchmarks/frozen_protocols/evaluation.sha256
echo 'Pinned payload hashes and frozen evaluation protocol match.'
