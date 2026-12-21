#!/bin/bash
set -euo pipefail
id=$1
shift
echo -e "\n## $id • 21 December 2026\n$1" >>PROJECT_STATE.md
echo -e "\n### $id\n$2" >>DECISION_LOG.md
shift 2
for f in EXPERIMENT_REGISTER MODEL_REGISTER SCIENTIFIC_BLOCKERS COMPETITIVE_REGISTER ACCEPTANCE_MATRIX;do
 echo "$id,$1" >>"$f.csv"
 shift
done
p=agents/handoffs/22.json
jq --arg name "$id" '.status=$name|.completed+=[$name]|.files=["reports/phase_4e","reports/phase_4f","benchmarks/phase_4e","experiments/phase_4e","scripts/phase_4ef"]' "$p" >tmp/ef/status
mv tmp/ef/status "$p"
