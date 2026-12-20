# What generalizes across chemical systems?

**Do not rely on a random-row score for selecting new compounds.** The system median with additive fallback attains 0.2290 MAE on random rows. Training contains the same system for 25,094 of 25,228 test rows. Jointly withholding solutes and their papers raises error to 0.9067. A solvent-only median is identically effective there because all solute-specific lookups are unavailable.

## P2-A | BigSolDB 2.2

The 125,752 rows remain descriptive observations. Row-weighted error gives longer series more influence. A single deterministic holdout per axis, no tuning, finite positive kelvin and 0 < x < 1. Errors in log10 mole fraction. The last column uses system median, then additive solute adjustment to solvent median, then solvent median for new solutes. Unknown solvent falls back to global before adjustment.

| Split | Test rows | Global MAE | Solvent MAE | System with fallback MAE |
|---|---:|---:|---:|---:|
| Random row | 25,228 | .9224 | .8563 | .2290 |
| Solute | 26,837 | .9537 | .9121 | .9121 |
| Solvent | 39,971 | .8529 | .8529 | .5534 |
| Article | 24,163 | .9317 | .8911 | .8265 |
| System | 25,059 | .9298 | .8772 | .5428 |
| Scaffold | 14,467 | .9579 | .9117 | .9117 |
| Joint solute and article | 25,435 | .9533 | .9067 | .9067 |
| Warm band | 27,553 | .9331 | .8957 | .5136 |

The article-only test shares 239 systems and 58 exact observation keys with training. The solute-only test shares 68 articles. The joint test shares zero exact solutes, RDKit canonical isomeric solutes, articles or systems, though 49 scaffold keys remain shared. The scaffold-only split shares 18 articles. One acyclic bucket and differing group sizes explain why test proportions can vary. See overlap.csv for every partition pair. Coincident keys flag possible reuse, not proof of duplication. Aliases, related papers, unlabelled forms and common laboratory protocols still matter.

Across 277 joint test components the solvent median has macro MAE 0.9823 and worst-component MAE 4.8055. The nominal 90% interval covers all rows in 95.31% of components at a practically wide ±3.2423 log units. Its untruncated upper end can exceed the physical maximum. The system fallback warm test covers only 65.63% of systems and 70.45% of rows after calibrating on a cooler band. It yields 46 nonphysical log predictions. Withholding warmer observations changes the target distribution. A coverage guarantee would require exchangeable groups.

Among 2,696 joint test panels the solvent median selects a measured maximum in 42.06% of panels and captures it in the top three in 75.96%. Pairwise concordance is 64.24% over 92,598 unequal pairs. Six duplicate panels were excluded. Panel size and availability vary with split. Rankings concern single-temperature solubility. The separate transfer experiment assesses cooling. No safety approval follows.

## External checks and overlap

FreeSolv v0.52 replay compares 642 archived GAFF estimates to archived experimental hydration free energies. Bias +1.3261, RMSE 6.4499 and MAE 4.6590 kJ/mol and Pearson r 0.9328 fall within the v0.5 paper's quoted bands. This verifies summary scoring, without rerunning molecular dynamics. Hydration omits the solid-state contribution. Source links and roles are in reference_benchmarks.csv.

SoluBench uses BigSolDB 2.0 and MixtureSolDB. It cannot certify independence from either lineage. The separate published five-solvent BigSolDB 2.1 evaluation uses a different holdout. SolProp CombiSolu-Exp shares 43 article IDs with BigSolDB, accounting for 3,329 included rows, and HighT shares 8 article IDs over 92 rows per research/datasets/solprop_inventory.csv. These counts signal dependence and cannot identify exact duplicate values. No pretrained weights enter P2-A. Require hashed pretraining membership and compatible endpoint units, or prospective validation from withheld sources, before a head-to-head claim.

## Replay

From workspace root run `bash benchmarks/replay.sh`. The reference scaffold file is frozen, optionally rebuild with RDKit 2026.09.3 via benchmarks/reference_scaffolds.py. Three Rust tests cover band edges, fallback logic and rank ties. Repeated x86-64 release evaluations yielded identical four artifact hashes. time_first.csv and time_second.csv list wall, user, system seconds and peak RSS KiB in that order, excluding build and reference key generation. Wall times 4.04 and 4.80 s, peaks 117036 and 116980 KiB on a shared machine. No performance superiority inferred. File hashes are environment-specific. For cross-platform comparisons check counts exactly, aggregate errors to 1e-10, and inspect any changed ties. The original preliminary benchmark split was unavailable. These numbers describe a fresh comparison. Keep future hyperparameter search nested inside training, exclude all published diagnostics from final validation and hold a new blind panel.
