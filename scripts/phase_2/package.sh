#!/bin/bash
# Bundle the checked evidence without refitting.
set -euo pipefail
cd "$(dirname "$0")/../.."
dest=reports/phase_2
b=benchmarks/phase_2
mkdir -p "$dest"
sha256sum --quiet -c "$b/science.sha256"
jq -s 'map({key:(.key),value:.data})|from_entries' < <(
 for f in "$b"/final/*.json "$b"/{fastsolv,fastsolv_delta,feos}.json research/phase_2/{legacy,journal_results,new_inventory}.json;do
 key=$(basename "$f" .json)
 jq -c --arg key "$key" '{key:$key,data:.}' "$f"
 done
) >"$dest/results.json"
jq -e '.reference_check.assignments==300918 and .cooling.menus==237 and .fastsolv.matched.n==21037' "$dest/results.json" >/dev/null
jq -r '(["task","model","n","components","row_mae","macro_mae","rmse","mean_component_interval_width","group_coverage"]|@csv),
 (to_entries[]| select(.key|test("^(blind|graph|thermal|steric|mixtures|temp[23]_)"))|.key as $k|.value|to_entries[]|.key as $m|(.value.regression//.value)|[$k,$m,.n,.groups,.mae,.macro,.rmse,.component90.mean_width,.component90.groups]|@csv)' "$dest/results.json" >"$dest/scores.csv"
.venv/bin/python scripts/phase_2/report.py
sha256sum "$dest/results.json" "$dest/scores.csv" output/pdf/SolventIQ-Phase-2.pdf >"$dest/package.sha256"
