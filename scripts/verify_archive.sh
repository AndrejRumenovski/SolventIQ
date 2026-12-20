#!/usr/bin/env bash
# Match the archived bytes to the pinned campaign copy, without unpacking them.
set -euo pipefail
cd "$(dirname "$0")/.."
sha256sum -c reports/verification/archive.sha256
sha256sum --quiet -c data/manifests/raw.sha256
archive=$(cut -c 67- reports/verification/archive.sha256)
tar -tf "$archive" > /dev/null
tar -xOf "$archive" data/manifests/raw.sha256 | cmp - data/manifests/raw.sha256
tar -xOf "$archive" DATASET_REGISTRY.csv | cmp - DATASET_REGISTRY.csv
echo 'Local raw snapshot, embedded manifest and dataset index verified.'
