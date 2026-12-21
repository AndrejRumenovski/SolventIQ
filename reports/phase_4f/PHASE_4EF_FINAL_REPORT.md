# Phase 4E–4F • scientific and product decision

**21 December 2026 · branch phase-4ef · Workbench 0.4.2 · internal Linux candidate**

The strongest routine improvement was in solvent ordering with one reference. The locked model raised best-solvent identification from **55.01% to 63.03%** on the same 2,367 panels. The paired improvement was 8.03 percentage points, with a 95% component interval of 4.73 to 11.55 points. Concentration MAE fell **8.88%**, from .45089 to .41087. The primary target was below .40. No original predictive gate is qualified for production.

[Illustrated PDF](../../output/pdf/SolventIQ-Phase-4EF.pdf) · [All quantitative comparisons](ACCEPTANCE_GATE_MATRIX.csv) · [Performance](PERFORMANCE.csv) · [Model inventory](MODEL_COMPLETENESS_MATRIX.csv) · [Reproduce](REPRODUCING.md) · [Learning guide](../../learning/phase_4ef/GUIDE.md)

## Results worth pursuing

| Workload | 4BCD anchor | 4EF | Interpretation |
|---|---:|---:|---|
| Blind · 24,129 rows, 247 linked groups | .72496 | .75251 | Locked winner worsened by .02756. Keep the forest as a historical control. |
| One reference · 203 groups | .45089 | .41087 | Improved on matched panels. Secondary contrast .39917 and adaptive .39723 are development evidence. |
| Three-way hit with a ranking objective | 55.01% | 65.57% | Secondary +10.56 points [6.38,15.02]. No prospective screen. |
| Ten anchors · 33 groups | .19059 | .16977 | Contrast and nearest blend. Paired difference interval includes zero. |
| Measured thermal properties · 86 groups | .51345 | .47171 | Joint learning beat the point estimate. Paired interval crosses zero. |
| Thermal plus both calculated surfaces · 31 groups | No prior matched trial | .34188 | COSMO-SAC composition solve versus .43841 ideal and .33394 joint ML. Requires measured properties. |
| Endpoints · mole / mass | .19099 / .20386 | .22588 / .21970 | Both worse. Mole recall and precision fell to 24.1% and 21.0%. |
| Historical simultaneous article coverage | 136/151 | 136/151 | Width .549 has no user or site approval. New blind widths exceed five logs. |
| Optimistic violations and exact full-box retention | 7.46% / 81.48% | unchanged | Half padding reaches 4.66% and 91.53% in separate scenarios. Adverse retention only 75.13%. |
| Best candidate after two checks | 171/237 control | 170/237 | Adaptive rival check did not help. |

Except where separately labeled, concentration loss is mean absolute error in log10 solute mole fraction. Numbers of linked components are statistical resampling units inferred from available identifiers. Shared laboratories and undisclosed links remain possible. The full matrix reports absolute and relative gains in the favorable direction. Intervals on differences use candidate minus named control. The original failed-gate scenarios and diagnostic alterations are separate rows.

## Why the results changed

The [failure analysis](../phase_4e/SCIENTIFIC_FAILURE_ANALYSIS.md) found a common offset responsible for 70.13% of squared error inside panels with at least three readings. Conditioning targets that offset. Centered and pairwise losses teach relative solvent effects. A single anchor does not identify all interactions. The [shortlist check](../phase_4e/UNCERTAINTY_VALIDATION_REPORT.md) retained almost five out of six candidates to cover the best reliably. Of 32 evaluated settings none met both exploratory utility conditions. Do not interpret the historical hit improvement as license to discard untested candidates.

The most informative physical experiment used 1,317 rows with DSC and unique calculated surfaces. Infinite dilution gave 24 impossible concentrations with refitted coefficients. The composition solve returned a bounded root for every row. A distinct Rust re-evaluation checked both parameter sets and found a maximum natural-log residual below 1.22e−9. A bracketed root does not establish single-phase stability. The low error on this subset cannot be credited to blind prediction. [Thermodynamic assessment](../phase_4e/THERMODYNAMIC_QUALIFICATION.md).

## Competitive position

[FastSolv replay and ambient check](../phase_4e/FASTSOLV_COMPARISON.md). On 21,037 comparable rows FastSolv .41783 beats both the earlier forest .69780 and the new primary .74018. Outside the v1 overlap screen FastSolv .64718 versus the forest .68611 remains unresolved. With identical conditioning on 831 outside-screen panels, contrast .30258 versus FastSolv-based .31712 has a paired difference [−.04920,+.01769]. No demonstrated lead. SolProp ambient values use a different volume convention. The additional comparison is indicative only. Four synthetic balances matched Calc. No human time saving or proprietary product superiority was demonstrated.

[Task-specific competitor matrix](../phase_4e/COMPETITIVE_SUPERIORITY_MATRIX.csv) · [External times](../phase_4e/COMPUTATIONAL_COMPETITOR_RESULTS.csv) · [Accuracy and cost](../phase_4e/ACCURACY_PERFORMANCE_FRONTIER.md).

## Product decision

Run the local Linux package at target/phase_4ef/SolventIQ-Workbench-linux-x86_64.tar.gz under the [installation guide](INSTALLATION_GUIDE.md). The application provides reviewed measured interpolation, mixture and fusion studies, equilibrium arithmetic, comparison and planning diagnostics, user-supplied bounds, profile validation, saved revisions, PDF/JSON export and backup. No molecular predictor, learned alert, autonomous laboratory action or synthetic probability is enabled. A user must confirm the physical inputs. The prior 0.4.1 release remains intact.

Ninety-three tests pass per build mode versus 79 previously. Forty matched process pairs agree scientifically. Median wall time on 20,000 rows was 268.505 versus 265.364 ms and peak memory 103,252 versus 103,264 KiB. An independent assembly of the same release binary reproduced the archive digest. First and final archives are distinguished in the evidence. Native Windows, industrial use, advisory remediation, legal review and external validation remain open. No distribution was performed.

[Product scope](PRODUCT_CAPABILITY_MATRIX.csv) · [Workflow checks](PRODUCT_QUALIFICATION_REPORT.md) · [Verification](INDEPENDENT_VERIFICATION.md) · [Security](SECURITY_REVIEW.md) · [Rights](LICENSE_REGISTER.csv) · [Next evidence and pilot protocol](PHASE_5_READINESS.md).

## Research record

* [Data acquisition and missing metadata](../phase_4e/DATA_ACQUISITION_REPORT.md), [bottleneck priorities](../phase_4e/SCIENTIFIC_BOTTLENECK_REGISTER.csv) and [precommitments](../phase_4e/INDEPENDENT_BENCHMARK_PROTOCOL.md).
* [Representation](../phase_4e/MOLECULAR_REPRESENTATION_REPORT.md), [training](../phase_4e/ADVANCED_ML_REPORT.md), [physical inputs](../phase_4e/PHYSICS_INFORMED_AI_REPORT.md), [conditioning](../phase_4e/FEW_SHOT_LEARNING_REPORT.md) and [ranking](../phase_4e/SOLVENT_RANKING_REPORT.md).
* [Binary profiles](../phase_4e/MIXTURE_PREDICTION_REPORT.md), [cooling decisions](../phase_4e/CRYSTALLIZATION_OPTIMIZATION_REPORT.md), [experimental planning](../phase_4e/EXPERIMENTAL_DESIGN_REPORT.md) and [competitor protocol](../phase_4e/COMPETITIVE_BENCHMARK_PROTOCOL.md).

The new Leeds dissolution cases were evaluated once and are now retired. All historical and follow-up scores are retrospective. Missing independent chemistry, unknown exposure, assay covariance, unresolved phase and parameter support, platform tests and commercial approvals prevent a complete qualification decision. No further tuning against these labels is justified.
