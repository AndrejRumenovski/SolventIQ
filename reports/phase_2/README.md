# SolventIQ Phase 2 | decision brief

**Keep a research program for choosing informative measurements. Defer autonomous screening and product investment.** The best-supported use is helping a scientist estimate missing values from existing measurements on a known compound. A useful system must improve actual shortlist quality. Reducing error alone did not establish that improvement.

[148-page report](../../output/pdf/SolventIQ-Phase-2.pdf) · [Scorecard](targets.csv) · [108 model scores](scores.csv) · [Consolidated JSON](results.json) · [Blockers and risks](blockers.csv) · [Phase 3 handoff](phase_3.md) · [Pilot outline](pilot.md)

The contents page links to both studies and the scientific supplement. Page 148 lists the 30 files available in the PDF attachments panel. Raw experimental archives and model weights remain separate.

## Strongest and weakest evidence

- On 24,129 rows and 247 unseen connected components, the enhanced forest improved on the matched baseline from 0.7753 to 0.7250 log₁₀ mole-fraction MAE. The paired macro improvement interval excludes zero. It missed the blind target.
- At one reference the three hidden queries on 2,367 panels reached 0.4509, against 0.4754 for the same-reference offset. Best-of-three hit rate stayed at 55.0% relative to the uncorrected blend. At five references the fixed 33-compound cohort reached 0.2189 with 66.7% top choice. Ten gave 0.2180. The remaining simultaneous intervals are wide.
- Measured thermal inputs and a learned residual reached 0.5135 against 0.5995 on matched DSC observations. The sparse FeOs probe on two development solutes cannot establish generality.
- With endpoints alone, the mole-fraction composition forest detected 355 of 564 strong enhancements with 522 false alerts. After one interior measurement the simple excess correction detected 408 of 474 remaining cases with 55 false alerts. The latter changes the non-endpoint targets and costs an extra observation. Mass-based results were weaker.
- An article-calibrated temperature interval covered all blocks for 136 of 151 historical NIST papers at a mean width of 0.5486. This historical point estimate needs a new external evaluation.
- At the 75% recovery floor, 19 of 181 direct selections failed. A five-point margin reduced failures to 1 of 152, but yielded valid choices for only 151 of 189 feasible menus. A 20% check policy scored 206 best candidates vs 202 for highest-first. The difference is inconclusive. The comparison with FastSolv remains confounded by exposure and target mapping.
- No prospective measurement, new site, payment signal, commercial rights clearance or measured cost saving. No site approvals inferred from the history.

## Evidence map

| Need | Where to look |
|---|---|
| Starting state, design and host | [Snapshot](../../benchmarks/phase_2/start.md), [assignment](../../benchmarks/phase_2/protocol.md), [models](../../benchmarks/phase_2/models.md), [extensions](../../benchmarks/phase_2/engineering.md), [hardware](../../benchmarks/phase_2/host.txt) |
| Data and rights | [Inventory and attribution](../../research/phase_2/inventory.md), [file ledger](../../research/phase_2/acquisition.tsv), [Cargo declarations](../../research/phase_2/rust_licenses.csv), [Phase 1 IP](../../research/intellectual_property/rights_review.md) |
| Experiments | [Rust workspace](../../experiments/phase_2/), [methods](../../research/phase_2/methods.md), [development](../../benchmarks/phase_2/dev/), [final](../../benchmarks/phase_2/final/), [learning curves](../../benchmarks/phase_2/final/learning.csv) |
| Decisions | [Workload and failure counts](../../benchmarks/phase_2/final/workload.csv), [constraints](../../crates/optimization/src/envelope.rs), [competition](../../research/phase_2/competition.md), [ROI inputs](roi.csv) |
| Assurance | [Verification](verification.md), [reference calculations](../../benchmarks/phase_2/final/reference_check.json), [package hashes](package.sha256) |
