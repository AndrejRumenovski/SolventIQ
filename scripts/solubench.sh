#!/usr/bin/env bash
set -euo pipefail
id=4ea06a4ef87859c52117cc4afee382402e82584c
p=data/raw/solubench/$id.zip
mkdir -p data/raw/solubench
if test ! -f "$p";then
 curl -fsSL --retry 3 -C - "https://codeload.github.com/levakrasnovs/SoluBench/zip/$id" -o "$p.part"
 unzip -tq "$p.part"
 mv -n "$p.part" "$p"
fi
if test -e data/manifests/solubench.sha256; then sha256sum -c data/manifests/solubench.sha256;else sha256sum "$p" > data/manifests/solubench.sha256;fi
