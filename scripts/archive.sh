#!/usr/bin/env bash
# Assemble a local, lossless research snapshot. Includes held and restricted sources.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p data/archives
df -h data
sha256sum --quiet -c data/manifests/raw.sha256
name="data/archives/SolventIQ-$(sha256sum data/manifests/raw.sha256 | cut -c1-12).tar"
if [[ ! -e $name ]]; then
 tar --format=gnu --sort=name --mtime='UTC 2026-12-20' --owner=0 --group=0 --numeric-owner --mode='u+rw,go-rwx' --exclude='*.part' --exclude='*.lock' -cf "$name.part" data/raw data/metadata data/manifests DATASET_REGISTRY.csv
 tar -tf "$name.part" >/dev/null
 mv -n "$name.part" "$name"
fi
sha256sum "$name" > data/archives/local.sha256
sha256sum --quiet -c data/archives/local.sha256
stat -c '%s bytes %n' "$name"
