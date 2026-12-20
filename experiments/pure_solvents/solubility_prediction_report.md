# Pure-solvent benchmark | P2-B

**Decision. Retain the character model as a comparator. Do not use these estimates to select process solvents.** The fresh Rust reconstruction beats its own solvent median but produces physically impossible predictions and extremely wide uncertainty intervals.

## What was reproduced

The target is log10 of the saturated solute mole fraction from [BigSolDB 2.2](https://zenodo.org/records/22648301), Krasnov and colleagues, building on [their 2.0 publication](https://www.nature.com/articles/s41597-025-05559-8). Raw P2 includes all 125,752 rows, including salts, different methods, incomplete solid information and shared unresolved solvent tokens. This reproduces a screening benchmark. Its domain does not establish equivalence of all measurements. No concentration conversion is used.

The user supplied three point estimates on two holdouts. They supplied no row assignments, seed, vectorizer, regularization, preprocessing code, or train fraction. [P2-B](protocol.md) is a fresh reconstruction. Global and solvent medians agree with the independently implemented P2-A results within 1e-12. The prior six point estimates were not recovered.

| Predictor | Prior solute | Current solute | Prior DOI | Current DOI | Current joint |
|---|---:|---:|---:|---:|---:|
| Global median | 0.8693 | 0.9537 | 0.8909 | 0.9317 | 0.9533 |
| Solvent median | 0.8197 | 0.9121 | 0.8488 | 0.8911 | 0.9067 |
| Character ridge with temperature in reconstruction | 1.0016 | 0.7921 | 0.8440 | 0.7920 | 0.8207 |
| Character ridge, solute only | — | 0.8538 | — | 0.8542 | 0.8859 |
| Character ridge, solute and solvent | — | 0.8060 | — | 0.7999 | 0.8299 |
| Nearest solute within solvent | — | 0.9295 | — | 0.8931 | 1.0143 |
| Test records | — | 26,837 | — | 24,163 | 25,435 |
| Test groups | — | 348 | — | 349 | 277 |

Each error is row MAE. The joint split separates connected components of publication IDs and exact solute SMILES. The solute and DOI columns isolate one axis each. See [overlap audit](../../benchmarks/overlap.csv). Exact strings cannot resolve structure aliases and DOI overlap cannot resolve reused experiments across different papers. The target is continuous and unbounded regression may yield x >= 1. We preserved these errors.

## Failure analysis

1. The global baseline changes by 0.0844 on held-out solutes. This discrepancy exists before feature selection, so differences in split or population must be investigated before attributing the earlier failure to molecular representation. The loss direction reverses for this specification. Character n-grams are local text patterns, sensitive to alternative SMILES and blind to explicit crystal packing. The additive design cannot learn a pair-specific affinity or a pair-specific temperature slope. On joint rows the fitted common increment is 0.3510 log units per 25 K, unsupported as a universal physical constraint.
2. DOI holdout includes 6,691 rows whose solute is known from training. Temperature ridge MAE is 0.7081 there. On 5,258 DOI-held-out rows with distinct strings and best solute cosine in [0.7,0.9), ridge loses to solvent median, 0.9133 vs 0.8756. This is a plausible failure mode rather than proof of what happened in the prior run.
3. Joint train MAE is 0.5704, test 0.8207 and group-weighted test 0.8874. Worst group MAE is 3.8379. Average dropped solute n-gram share is 1.00%. Small token loss does not imply chemical proximity. At maximum cosine below 0.7, ridge loses to solvent median, 1.2705 vs 1.1745, with 38 impossible outputs among 246 rows. Only three test groups and one calibration group contribute here. The finite 90% group radius is undefined for this subset. Removing '-' test solvent tokens alone changes full joint ridge MAE to 0.8197. The training population for this diagnostic remains unchanged.
4. Overall joint ridge gives 238 nonphysical outputs. The 90% maximum-error group interval has radius 3.2143 decimal log units and observed group coverage 93.86%. This is a factor of roughly 1,638 per side about the central x. Publication group coverage is 88.25%. These are simultaneous group diagnostics under uncertain exchangeability. Neither supplies a usable per-compound guarantee.

## Additional information changes the question

**Measured solid properties.** For 8,049 joint rows across 84 connected groups with equilibrium, before-and-after XRD, no observed phase change and matching DSC inputs, ideal solubility MAE is 0.7736. The solvent-specific median residual correction gives 0.6863, compared with 0.7249 for temperature ridge and 0.8336 for solvent median on those same rows. The correction yields 12 nonphysical outputs. It fits a population offset rather than a transferable activity-coefficient model. The molar enthalpy is positive and converted from kJ/mol to J/mol. Below melting, the integrated constant-enthalpy, unity-activity approximation and assumptions are in [the protocol](protocol.md) and [the dataset's methods](https://zenodo.org/records/22648301). DSC and XRD metadata come from the test paper. No DSC value is implied available before a new experiment.

**Measured reference in another solvent.** For 19,562 joint targets across 261 groups, an observed anchor at exactly the same T shifts all training solvent medians for this panel equally. MAE falls to 0.6077 vs 0.7976 for temperature ridge and 0.8818 for solvent median. The anchor shift preserves the solvent-median ordering among remaining candidates by construction. It cannot improve those ranks. It produces 236 impossible outputs. Reference and query use the same nominal form label, which may be absent and cannot rule out solvent-specific phase effects. See [ASKCOS](https://askcos.mit.edu/guide/3-Advanced-Usage/3.5-Utilities.html) for an established workflow accepting a measured reference.

**Published comparisons.** [Vermeire, Chung and Green](https://pubs.acs.org/doi/abs/10.1021/jacs.2c01768) combine dissolution properties and evaluate against curated literature. [The 2025 Nature Communications study](https://www.nature.com/articles/s41467-025-62717-7) examines extrapolation with an earlier database. Their reported scores do not transfer to this target and split. Do not convert molar concentrations to mole fractions without the concentration basis and density information. The separate [conditional extrapolation experiment](../transfer/results.json) investigates van 't Hoff shape using two temperatures in the same system. Its information requirements preclude direct comparison to P2-B.

## Replay and independent controls

From repository root, run `bash experiments/pure_solvents/replay.sh` after acquiring the inputs. This checks the protocol and data hashes, runs the three Rust tests, builds the executable and checks serialized models, ordinal-mapped predictions and CSV/JSON metrics. The reference machine recorded 9.18 s and 111,864 KiB peak RSS for a single release run including CSV I/O, model training and evaluation on all three splits. Concurrent activity and build settings can affect runtime. Exact hashes are same-machine checks. Differences in floating-point details across platforms warrant numerical comparison.

Ridge solves the symmetric regularized normal equations in f64 with nalgebra Cholesky. A nonfinite result or relative residual at least 1e-10 fails the calculation. Empty calibration support or insufficient finite-rank groups leaves interval fields blank. Unit tests check an analytic linear example to 1e-12, the ideal relation to 1e-13 and invalid input rejection. Vocabularies and coefficients in models.json use column zero for intercept and the last column of ridge_T for centered temperature. Other coefficients follow integer indices in the corresponding vocabulary tables. Prediction ordinals are 1-based logical records after the header. Columns beginning with anchor refer to the revealed input and conditional output.

Optional independent verification after the Rust run finishes uses `OPENBLAS_NUM_THREADS=1 .venv/bin/python experiments/pure_solvents/reference.py`. The script reconstructs both single-axis splits, medians, vectorizers, design matrices and linear solves from raw data with scikit-learn and SciPy. The maximum prediction discrepancy was below 3.3e-12 across 51,000 held-out records at tolerance 1e-8. An early concurrent replay exposed a transient empty output file. Predictions are now staged and renamed on completion. Run reference checks after replay.
