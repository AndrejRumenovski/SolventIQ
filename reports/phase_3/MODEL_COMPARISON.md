# What changes the prediction?

The Phase 2 replay recovered the same held-component estimates on 24,129 observations, 247 components. Prediction target is log10 solute mole fraction. Folds and checkpoint controls are in BENCHMARK_PROTOCOL.md. These are previously seen historical outcomes, with no new protected test score. No new model has an independent out-of-distribution score. Reported scaffold, solvent and paper tests are internal diagnostics.

| Reproduced blind control | MAE | Mechanism |
|---|---:|---|
| Solvent median | .9422 | Training lookup and global fallback |
| Ridge | .8421 | Standardized linear |
| Random tanh projection | .8023 | Fixed nonlinear features plus linear fit |
| Fingerprint kernel | .8384 | Solute residual covariance |
| Historical RF | .7753 | 24 trees |
| Boost | .7729 | Gradient boosted trees |
| Shared message encoder with product | .7632 | Learned role interaction |
| Graph plus volume | .7521 | Conformer information when available |
| Equal blend | .7382 | Fixed four-way prediction prior |
| Enhanced RF | .7250 | 36 trees and feature additions |

See benchmarks/phase_2/{dev,final}/blind.json, graph.json and domains.json for paired scores, calibration and historical novelty. Rust SmartCore, Candle and Nalgebra are already sufficient for these tasks. The graph system uses one neighbor aggregation, 16 shared units and a 32-channel predictor. No pretrained weights. Prior times and model definitions remain in benchmarks/phase_2/resources.txt and models.md. Archived fit times are environment-specific. We did not recover separate peak RSS or exact trained parameter counts for each historical learner.

## New model ledger

| Family | Fitted size and training | Output and uncertainty | Time and memory location |
|---|---|---|---|
| Matched A–G forests | 36 trees, realized node counts, dimensions and JSON bytes per arm in forest.json | raw log x, component maxima, scaffold/solvent/quality | forest_times.csv, timing.csv |
| Conditional controls | 0 trainable weights beyond frozen blend. k reference residuals, Gaussian n² covariance | bounded log x, flat and scaled grouped bands | rank trace and timing.csv |
| Pair and list rankers | 25 coefficients each plus shared training means/SDs, 80 full steps at .05, L2 .01 | relative score, no concentration interval | joint training in profile.sh |
| Temperature | two closed-form coefficients from two observations | grouped residual scales, diagnostics.json | baseline temperature runner |
| Mixture | 0, 1 or 2 local residuals, no global refit | raw log x, separate calibration by basis and arm | mix in timing.csv |
| Confirmation | no trained parameters, .75 floor | corrected observation plus abstention | decision in timing.csv |

All Phase 3 JSON/CSV references above are in benchmarks/phase_3. Null values mean undefined or unavailable. Individual per-policy RSS and separate ranker inference are not isolated from the shared run. Missing validation columns are unmeasured, never zeros. The pre-fit extension fixed settings without Stage 3 tuning. The sole source challenge tests temperature formulas only.

Nested forests improve as the number of connected training groups grows. Early IDs follow the source identity table, so sample size and chemistry mix move together. Training exposure, sparse solvent coverage, method differences, thermal inputs and experimental discrepancies are plausible contributors. They cannot be partitioned into independent causal percentages. No evidence warrants paying the cost of larger graph or neural ensembles. Elastic net, learned solvent encoders, extra boosting searches, quantile forests, meta-learning, Burn, Faer and Argmin remain unevaluated here. They would not resolve the absent external workflow, phase evidence or fees. A new method needs a blinded decision outcome above a competent worksheet before integration.
