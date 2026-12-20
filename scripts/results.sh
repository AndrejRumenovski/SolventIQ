#!/usr/bin/env bash
# Bundle existing evidence, without refitting or recalculating scientific results.
set -euo pipefail
cd "$(dirname "$0")/.."
jq -n \
  --slurpfile audit research/audit/audit_checks.json \
  --slurpfile xml research/audit/external_check.json \
  --slurpfile census research/thermophysical/census.json \
  --slurpfile internal experiments/transfer/identified/results.json \
  --slurpfile external experiments/transfer/external.json \
  --slurpfile response reports/audit_response.json \
  --slurpfile floor research/optimization/retrospective_screening_experiments/direct.json \
  --slurpfile market research/market/economics.json \
  '{
    version: "2026-12-20",
    decision: "Defer product development. Consider authorized retrospective validation only.",
    scope: "Local research. Independent checks share source observations with the main results. Never sum across overlapping datasets.",
    payloads: $audit[0].archive,
    pure_release: $audit[0].pure,
    mixtures_with_known_endpoints: $audit[0].mix,
    thermoML: ($census[0] | {articles_json,articles_xml,distinct_standard_inchikeys,pure_or_mixture_json,pure_or_mixture_xml}),
    grouping: "../research/quality/independent_sample_counts.csv",
    conditional_log10_mole_fraction: {
      inputs: "Two warmer measurements of the same system. Constant uses middle point. Linear-in-T comparator added post hoc.",
      identified_primary: $internal[0],
      new_sources: $external[0],
      independent_xml: $xml[0],
      audit_response: $response[0]
    },
    constrained_screen: $floor[0],
    independent_checks: $audit[0],
    economics_usd: $market[0],
    limitations: ["../BLOCKERS.md", "audit_response.md", "phase_2_handoff.md"]
  }'
