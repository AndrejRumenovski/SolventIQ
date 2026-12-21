# SolventIQ

## Workbench 0.4.2 • Phase 4E–4F

[Qualification and limits](reports/phase_4f/PHASE_4EF_FINAL_REPORT.md) · [Illustrated PDF](output/pdf/SolventIQ-Phase-4EF.pdf) · [Install locally](reports/phase_4f/INSTALLATION_GUIDE.md) · [Learning guide](learning/phase_4ef/GUIDE.md)

Local Linux candidate for measured-data review. Adds measured mixture and ideal fusion calculations. Molecular research models remain isolated. No external release or prospective qualification.

## Workbench 0.4.1 • Phases 4B–4D

[Decision and limits](reports/phase_4bcd/PHASE_4BCD_FINAL_REPORT.md) · [Illustrated report](output/pdf/SolventIQ-Phase-4BCD.pdf) · [Installation](reports/phase_4bcd/INSTALLATION_GUIDE.md) · [User guide](reports/phase_4bcd/USER_GUIDE.md) · [Verification](reports/phase_4bcd/REPRODUCING.md) · [Learning guide](learning/PHASE_4BCD_GUIDE.md)

Local Linux interactive prototype for synthetic reviews. Two versioned interpolation rules share the scientific engine. A joint-bound inventory check distinguishes maximum from point charge. Predictive research models remain offline. No customer data, automated recommendations or release approval.

[Scientific gates](reports/phase_4bcd/SCIENTIFIC_ACCEPTANCE_MATRIX.csv) · [Performance](reports/phase_4bcd/PERFORMANCE_REGRESSION_MATRIX.csv) · [Competition](reports/phase_4bcd/COMPETITIVE_SUPERIORITY_MATRIX.csv) · [Phase 4A history](reports/phase_4/PHASE_4_FINAL_REPORT.md)

## Phase 3 · measurement-analysis prototype

[Decision and evidence](reports/phase_3/PHASE_3_FINAL_REPORT.md) · [13-page study](output/pdf/SolventIQ-Phase-3.pdf) · [Workflow](reports/phase_3/PRODUCT_WORKFLOW_GUIDE.md) · [Learning guide](learning/phase_3/LEARNING_GUIDE.md) · [Reproduction](reports/phase_3/REPRODUCING.md)

Run `bash scripts/phase_3/demo.sh` for an offline synthetic review with the cached Rust dependencies. This prototype validates measurements, compares temperature correlations and calculates theoretical equilibrium recovery. It makes no automatic selection. Treat the generated JSON as confidential. Customer demand, external scientific validation and deployment rights remain open. Use the Phase 3 scratch scripts to reproduce archived results.

## Phase 2 · local research update

[Decision and evidence](reports/phase_2/README.md) · [148-page study](output/pdf/SolventIQ-Phase-2.pdf) · [Benchmarks](benchmarks/phase_2/final/) · [Verification](reports/phase_2/verification.md) · [Phase 3 handoff](reports/phase_2/phase_3.md)

One measured reference helped solubility estimates but left broad top-choice accuracy unchanged. Keep measurement-assisted shortlists in research. Autonomous solvent and composition decisions remain disabled. Run `bash scripts/phase_2/check.sh` for current checks and `bash scripts/phase_2/replay.sh` for an isolated replay with staged inputs. Historical commands below reproduce Phase 1 only and can write files in place. Use a separate checkout or `bash scripts/phase_2/baseline.sh`.

## Phase 1 record

Rust research workspace for solvent screening and cooling crystallization. **Defer product development.** On 665 temperature series from 151 external papers, a straight line in temperature gave a lower mean absolute error in log₁₀ mole fraction than the reciprocal-temperature curve, 0.0661 versus 0.0735. Both used the same two warmer measurements. The straight line was added during the audit. A prospective comparison would be needed to establish a repeatable advantage. Customer demand and commercial rights remain unverified.

[Decision brief](reports/executive_summary.md) · [28-page study](output/pdf/SolventIQ-Phase-1.pdf) · [Results JSON](reports/results.json) · [Phase 2 handoff](reports/phase_2_handoff.md) · [Open issues](BLOCKERS.md)

## Try a conditional calculation

Use Rust with Cargo and the checked-in lockfile. The example needs neither data downloads nor Python. The five inputs specify the target temperature in K, then two warmer temperatures in K and their measured saturation mole fractions. The example values illustrate the interface.

```sh
cargo run --locked --release -p solventiq-cli --bin estimate -- 280 300 0.01 320 0.02
```

The [calculation](experiments/transfer/README.md) extrapolates log₁₀ x against reciprocal absolute temperature. Signed equilibrium recovery assumes a saturated hot feed, a single unchanged solid form and fixed solvent inventory. A negative value indicates additional capacity to dissolve solute. No safety, phase stability, kinetic or plant yield conclusion follows.

## Evidence map

| Question | Start here |
|---|---|
| What did we acquire? | [Dataset registry](DATASET_REGISTRY.csv), [source registry](SOURCE_REGISTRY.csv), [acquisition manifest](data/manifests/acquisition_manifest.json), [search and exclusions](research/datasets/acquisition/acquisition_report.md), [literature](research/literature/scientific_review.md) |
| Which records can be compared? | [Dictionary](research/datasets/data_dictionary.md), [identity review](research/identity/identity_resolution_report.md), [quality audit](research/quality/data_quality_report.md), [group counts](research/quality/independent_sample_counts.csv), [ThermoML](research/thermophysical/thermodynamic_data_report.md), [SolProp](research/datasets/solprop_review.md) |
| Which calculations are verified? | [Physical models](research/thermodynamics/thermodynamics_review.md), [equations](research/thermodynamics/thermodynamic_equations.md), [Rust verification and FeOs](research/thermodynamics/engine/verification_report.md), [crystallization balances](research/crystallization/crystallization_feasibility.md) |
| What generalizes? | [Frozen protocols](benchmarks/frozen_protocols/), [evaluation](benchmarks/reproducibility_report.md), [performance by split](benchmarks/evaluation_results.csv), [pure](experiments/pure_solvents/solubility_prediction_report.md), [ML](research/ml/molecular_ml_report.md), [strict subset](experiments/pure_solvents/strict_review.md), [binary](experiments/binary_mixtures/binary_mixture_report.md), [SoluBench](reference/solubench/README.md) |
| Does it improve decisions? | [External comparison](experiments/transfer/external.json), [rechecks](experiments/transfer/remeasure.md), [constrained ranking](research/optimization/optimization_report.md), [independent audit](research/audit/independent_audit.md), [response](reports/audit_response.md), [risks](research/audit/risk_register.csv) |
| Who might pay? | [Competitors](research/competitors/competitor_matrix.csv), [prospects](research/market/customer_prospects.csv), [market](research/market/market_analysis.md), [unit economics](research/market/unit_economics.csv), [opportunity scores](reports/opportunity_scores.csv), [justification](reports/opportunity_inputs.csv), [sensitivity](reports/sensitivity.json) |
| What could ship? | [Architecture](research/intellectual_property/architecture.md), [libraries](research/libraries/suitability.md), [licensing](research/intellectual_property/rights_review.md), [dataset restrictions](research/intellectual_property/dataset_rights_matrix.csv), [patents](research/intellectual_property/patent_landscape.csv), [privacy](research/intellectual_property/security_and_privacy.md) |

## Reproduce from the project root

Tested on Linux with Rust 1.97.0. Use the default local target directory. The scripts use Bash, jq, GNU coreutils, tar, gzip, unzip, flock, GNU time and curl. Install the Rust formatter and Clippy for checks. Cargo may require network access to populate a fresh dependency cache. Original files, generated data and fitted weights are local only.

- **Existing campaign workspace** — run `bash scripts/check.sh` to check pinned payloads, deterministic results, formatting, lints and tests. Run `bash scripts/verify_archive.sh` to verify the private TAR and discovery snapshot.
- **New checkout with authorized access to the TAR** — first check its digest using `sha256sum -c reports/verification/archive.sha256` with the original filename under data/archives. In a fresh workspace, restore only data/raw with `tar -xf data/archives/SolventIQ-e77e6e2c272b.tar data/raw`. Keep this archive private. It includes material held for rights review.
- **Public reacquisition** — use `bash scripts/get_data.sh` in the absence of a local snapshot. It skips completed files and attempts to resume partial transfers. Publisher access and live discovery metadata can change. Investigate any mismatch before proceeding. The local archive preserves the exact metadata snapshot. The [blocked leads](research/datasets/acquisition/blocked.tsv) are outside the pinned set.
- **Recompute** — with verified inputs, run the following sequence. It regenerates experimental outputs and local timings in place. Timings and memory use depend on the machine. Preserve the recorded source and result hashes when investigating differences.

```sh
bash scripts/verify_inputs.sh
bash scripts/replay.sh
bash scripts/check.sh
```

The Rust path uses retained identity and scaffold reference tables. The scripts make no model API calls. See [performance notes](research/performance/README.md) for Criterion and thread experiments. Run `bash scripts/archive.sh` only with the complete original discovery snapshot. It checks the original hashes before assembling a local TAR.

## Independent references and report tools

Python 3.13.14 was used for independent checks and document preparation. With uv, create an optional environment via `uv venv --python 3.13 .venv` and `uv pip sync reference/requirements.txt`. The optional FeOs probe and Python thermodynamic comparisons have separate [reproduction instructions](research/thermodynamics/engine/verification_report.md). After the Rust replay, run the following from the root as needed.

```sh
bash research/audit/replay.sh
bash reference/solubench/reproduce.sh
cargo run --locked --release -p solventiq-cli --bin solubench
bash scripts/results.sh | cmp - reports/results.json
.venv/bin/python scripts/report.py
```

The report uses Noto fonts from /usr/share/fonts/truetype/noto. Review its prose, tables and figures whenever source results change. It records the reviewed December snapshot.

## Resume

[Project state](PROJECT_STATE.md) · [Roadmap](MASTER_ROADMAP.md) · [18 handoffs](TASK_REGISTRY.json) · [Decision log](DECISION_LOG.md) · [Research log](RESEARCH_LOG.md). Keep the research local. There is no authorization to publish, distribute data, contact prospective buyers or change a process.
