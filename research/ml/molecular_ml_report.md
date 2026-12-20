# Molecular transfer experiment | 20 December 2026

**The tree ensemble improved retrospective error, but its prediction interval is too wide to choose a manufacturing solvent with confidence.** The model can motivate a new experiment. The current test cannot establish industrial reliability, cost savings or a validated ranking.

## Matched comparison

[BigSolDB 2.2](https://zenodo.org/records/22648301), [Krasnov et al.](https://doi.org/10.1038/s41597-025-05559-8), CC BY 4.0. Each label is log10 of the reported dimensionless solute mole fraction, never molarity. The P2-C [protocol](training_protocols/p2c.md) and its frozen digests preceded model fitting. Preliminary A10 and A14 results were known. The test set now serves for reporting only. All values below are row-weighted MAE on the same parsed population within an axis. These assignments permit repeated temperature measurements within a single test group. They do not imply 25,280 independent replicate experiments.

| Rule | Held-out solutes | Joint solute and publication isolation |
|---|---:|---:|
| Global median | 0.9545 | 0.9535 |
| Solvent median | 0.9134 | 0.9080 |
| Graph features, ordinary least squares | 0.8008 | 0.8168 |
| Graph features, ridge | 0.8008 | 0.8166 |
| ECFP4 kernel residual | 0.7591 | 0.7760 |
| Fixed tanh hidden layer with ridge readout | 0.7356 | 0.7498 |
| Random forest | 0.7104 | 0.7272 |
| Gradient boosting | 0.7388 | 0.7513 |

A05's conservative structure validator rejected 628 solute rows and 319 rows with an unresolved solvent. The remaining 124,805 rows include multicomponent materials, undocumented solid forms and different methods. Treat these diagnostics separately from A08's strict assay subset. The [overlap audit](overlap.csv) shows 68 train/test articles in common on the solute axis and zero shared exact solutes or articles on the joint axis. The latter uses all pure-data connections before any structural exclusions. Structural analogues and partially specified stereochemistry can still cross folds. A10's domain differs, so subtracting its ridge error directly from the forest's error would conflate the model and sample.

The joint test comprises 275 components. Forest RMSE was 0.9290 and median absolute error 0.6159. Equal component weighting gave 0.7674 MAE with a worst component at 4.1728. The 10,886 rows where the nearest training solute's fingerprint similarity fell below 0.4 had MAE 0.8119, versus 0.6631 on the other 14,394 rows. The forest's 0.181 log-unit improvement over solvent median does not close this gap. A component-level split-conformal score uses each calibration group's maximum absolute residual. The 227th of 251 sorted maxima set a symmetric radius of 2.8247 log units. Coverage was 93.45% of test components. Dividing or multiplying by roughly 668 to form bounds before physical truncation gives little precision. Distribution shift or correlated groups can break calibration. The ECFP residual predictor produced 55 joint test log predictions at or above zero. All errors are raw, without clipping. Zero observed violations for the forest gives no guarantee under new conditions.

## What the algorithms test

All graph predictors except the kernel include reciprocal temperature and absolute differences between solute and solvent descriptors. The linear methods expose the limits of main effects and absolute differences. The hidden layer mixes those descriptors through fixed random nonlinearities. Only its output weights are trained. Trees can approximate nonlinear interaction patterns but may produce abrupt or flat temperature responses. They do not enforce phase stability or provide smooth derivatives for optimization.

For the fingerprint model use the binary [Tanimoto kernel](https://arxiv.org/abs/2306.14809) of explicit ECFP4 bits. For each training solute take the median target residual after subtracting the solvent median. Center these summaries about their mean m. The residual estimate at query q is m + k(q,X)ᵀ (K + 0.1 I)⁻¹ (r − m). Cholesky solves the linear system. A zero bit union has similarity zero. This GP mean has no solvent-specific interaction or temperature slope. We use empirical calibration instead of assuming that the GP noise model describes laboratory error. There is no hyperparameter search or fitted deep network.

The [message-passing framework](https://arxiv.org/abs/1704.01212) permits atom and bond updates before pooling. A candidate for later testing has separate solute and solvent encoders, temperature input and a solid-specific term, with sign and unit checks on any energy-based head. The [SolProp study](https://doi.org/10.1021/jacs.2c01768) and [fusion-cycle work](https://doi.org/10.1021/jacs.5c13746) motivate separating crystal contributions from solvent transfer. A10 evaluated an ideal-term residual on a DSC-conditional cohort. Restricting to known fusion properties changes the information budget. This run did not fit a GNN, train a private model or import third-party checkpoints. Training label reuse across SolProp and BigSolDB and missing solid identity prevent a clean claim for pretrained models. Any later export must compare identical molecules, temperatures, preprocessing, physical rejection behavior and predicted values on independent structures against fixed reference outputs before acceptance. See [frameworks](frameworks.csv) for Rust candidates.

## StericX decision

The founder's [StericX README](https://github.com/AndrejRumenovski/StericX/blob/main/README.md) at blob 037b111a2ae66ddd439867e4fe89b6e17ce9f288 describes conformer-aware steric descriptors on prepared structures. [Cargo.toml](https://github.com/AndrejRumenovski/StericX/blob/main/Cargo.toml) identifies steric_x 0.3.0 under MIT OR Apache-2.0. The repository includes both license texts. This says nothing about rights to proprietary geometry, calculations or the separately restricted evaluation archive. No StericX data or code entered training.

The two primary CSVs lack validated conformer ensembles, atom mappings and chemically agreed axes for ligand-style descriptors. A single arbitrary axis or a low-energy guess could measure conformer preparation artifacts. With prospective structures, lock protonation and stereochemical completeness, generate or obtain multiple conformers with documented weights, select rotationally invariant volume or surface features, and measure sensitivity to coordinates and weights. Compare the same frozen graph control with and without these features on matched cases. Report failures and missingness by chemical group. An incremental gain on this campaign remains untested.

## Reproducibility and rights

Run `bash research/ml/replay.sh`. Two Linux CPU runs reproduced both CSV digests and all 12 fitted model payloads byte for byte. The second also exported predictions and solvent medians. All loaded descriptor regressors reproduced their query vectors exactly, as did loaded residual models at each unique query solute. Analytical tests cover a rank-deficient linear design, a diagonal kernel solve, missing inputs and invalid temperatures. See [artifact guide](benchmark_models/README.md) and [full metrics](model_comparison.csv). The second run took 24.45 seconds and peaked at 154,832 KiB across both axes. Its joint forest batch took 44.91 ms for 55,049 cached vectors. Neither timing includes a service or customer workload.

Source manifests list SmartCore 0.9.1 and nalgebra 0.35.0 as Apache-2.0, Chematic 1.3.10 and postcard 1.2.0 as MIT OR Apache-2.0. These declarations cover code. Keep fitted artifacts local pending data rights, attribution, notices and derivative-use review. Review leakage, re-freeze on genuinely independent chemistry and compare solvent-ranking regret before any model promotion.
