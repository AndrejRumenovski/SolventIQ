# SolventIQ Phase 3 • final decision

**2 of 5 · MEASUREMENT-ANALYSIS PROTOTYPE.** Retain the local, scientist-reviewed measurement workflow. Do not sell, deploy externally, automatically select solvents or infer that experimental work was saved. The most plausible value is earlier detection of unreliable inputs and lower report-reconciliation cost. No laboratory has established that value yet.

[PDF study](../../output/pdf/SolventIQ-Phase-3.pdf) · [Run the workflow](PRODUCT_WORKFLOW_GUIDE.md) · [Acceptance matrix](ACCEPTANCE_GATE_MATRIX.csv) · [Reproduction](REPRODUCING.md) · [Learning guide](../../learning/phase_3/LEARNING_GUIDE.md) · [Roadmap](PHASE_4_ROADMAP.md)

## What the evidence supports

**Historical results reproduced.** Starting from 8a8ebc6 on a local branch, the Phase 2 archive replay recovered 65 test passes and all 44 frozen result hashes. Both original archives, score package and comparator summaries remain intact. The reference split is exhausted. The pre-fit registration is faaf3f2, primary implementation e793ef3 and separate diagnostic registration 48f4188. The final tested code at 6a4185b passed 64 tests in a clean Git archive, including four standalone study tests. These counts overlap. There are no new proprietary inputs, independent study results or release approvals.

**New source evidence.** Two 2026 article attachments contributed 362 experimental cells kept separate from trained models. The 64 daptomycin values supported a fixed eight-solvent temperature case. The 298 meropenem observations remain quarantined because of pH, hydration, volume basis and prior solute overlap. No lab-held test outcomes. The reciprocal curve beat the direct worksheet in one new paper, whereas the earlier challenge favored the worksheet. No useful generality claim.

**New retrospective research.** The 36-tree controlled baseline gave .7505, string additions .7260, interactions alone .7529, folded fingerprints .7962 and combined features .7250. No consistent geometry advantage. The reusable Gaussian updater reproduced .4509 one-reference MAE vs .4754 offset. Three-query best choice remained 55.0% against the blind blend. On a harder six-query task, one reference improved .708 to .413 but changed best choice only from 42.2% to 42.5%. Neither direct ranking loss showed a reliable win. The prior ideal-activity residual result of .5135 uses 86 DSC groups. Keep thermal data provenance explicit.

**Uncertainty and mixtures.** Broad one-reference simultaneous coverage .906 required mean width 4.24 log units. An exploratory disagreement scale narrowed mean interpolation width to .277 with .917 complete historical group coverage, without an approved useful width. Two extra mixture anchors reduced segment errors to .0668 mole and .0745 mass but mass-based enhancement recall remains only .239. Original endpoint gates fail. No stability-supported optimum.

**Decision experiment.** On 237 menus with 3,604 warm inputs the original zero-check gate still fails. With 237 additional perfect cold checks, requiring a passing highest-recovery measurement retained 187 of 189 feasible menus but found only 63 gross minima. Checking lowest predicted gross instead retained 173 and found 156 minima. The 456-check gross-first confirmation path retained 186 and found 171. Those simulated results use more information. Under a +.05 log adverse concentration stress 13 of the 187 highest-first selections would fail. No mechanism has demonstrated the required paired maximum-recovery advantage without loss of feasibility.

## Eight separate decisions

| Dimension | Verified evidence | Failed or unknown | Next test | Status |
|---|---|---|---|---|
| A. Research quality | Frozen hashes, independent numerical reconstruction and negative arms | Shared investigator and public outcomes | Independent study custody and exposure audit | Retrospective evidence |
| B. Scientific accuracy | Calibration improves average concentration, replicated balances | Blind, broad conditional, endpoint, external width and selection gates | New sites, families, form identities and noisy confirmations | Restricted |
| C. Software reliability | Locked build, tests, deterministic fixture and traces | No external installation, hardening or regulatory checks | Signed artifacts, input robustness and host testing | Local pass |
| D. Competitive differentiation | Equal-budget worksheet and confirmation controls | No timed advantage or clean vendor win | Match actual installed workflow and reviewer time | Unproven |
| E. Product usability | Runnable import, diagnostics, interpolation and report | No observed user or usability study | Counterbalanced tasks with error adjudication | Prototype |
| F. Customer demand | Public screening services and six possible routes | No budget owner, permission or payment | Authorized discovery only | Unknown |
| G. Commercial viability | Independently checked cost formulas | Reference supplier floor exceeds buyer ceiling | Measure workloads and test support capacity | Unsupported |
| H. External deployment readiness | Offline architecture and local permissions | Rights, confidentiality, security and prospective validation unresolved | Written clearance and scoped evaluation | Blocked |

The energy spent on new models should remain bounded until the review workflow can justify its cost. No proof of superiority over the incumbent spreadsheet, FastSolv, DWSIM or commercial packages. The modeled narrow-site intersection relies on high throughput and near-full capacity. No profit, purchase, recommendation, customer conversation or real laboratory decision is claimed.

## Evidence map

- [Opening state](PROJECT_STATE.md), [plan](RESEARCH_PLAN.md), [registration](BENCHMARK_PROTOCOL.md), [new data](DATA_REVIEW.md), [inventory](DATASET_INVENTORY.csv), [rights](DATA_RIGHTS_REGISTER.csv).
- [Models](MODEL_COMPARISON.md), [features](FEATURE_ABLATION_REPORT.md), [few shots](FEW_SHOT_LEARNING_REPORT.md), [ranking](SOLVENT_RANKING_REPORT.md), [physical checks](THERMODYNAMIC_VALIDATION.md), [mixtures](MIXTURE_RESEARCH_REPORT.md), [intervals](UNCERTAINTY_REPORT.md), [optimization](OPTIMIZATION_REPORT.md), [experiments](ACTIVE_LEARNING_REPORT.md).
- [Architecture](PRODUCT_ARCHITECTURE.md), [verification](INDEPENDENT_VERIFICATION.md), [benchmarks](../../benchmarks/phase_3/), [security](LICENSE_AND_SECURITY_REVIEW.md), [risks](RISK_REGISTER.csv).
- [Alternatives](COMPETITIVE_ASSESSMENT.md), [prospects](CUSTOMER_PROSPECTS.csv), [drafts](CUSTOMER_DISCOVERY_PLAN.md), [pilot](PAID_PILOT_PROPOSAL.md), [ledger](WORKLOAD_LEDGER.csv), [economics](COMMERCIAL_ECONOMICS.md).
