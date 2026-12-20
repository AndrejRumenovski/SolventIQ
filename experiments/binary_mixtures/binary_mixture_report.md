# Binary mixture transfer | M1

**Decision.** An empirical correction to two measured endpoints reduced average error on new solutes, yet it missed most interior enhancements. Restrict this research model to interpolation studies with independent experimental checks. Neither blind prediction nor optimization of solvent composition is supported by this experiment.

## Evidence and information budget

[Malikov et al., MixtureSolDB](https://doi.org/10.1038/s41597-026-07047-z), [Zenodo 18660057](https://zenodo.org/records/18660057), CC BY 4.0 at repository level. The [frozen protocol](protocol.md) binds the file hashes and [A08 exclusions](../../research/quality/data_quality_report.md). Of 175,166 rows, 28,870 endpoints represent 21,251 paper-specific single-solvent conditions, including 211 conflicting groups. The strict interior mask retains 125,745 rows. Excluding 49,994 without both exact endpoints and 3,196 more with endpoint conflict leaves 72,555. Neither alternate units nor endpoints count as additional test labels.

The Rust replay independently verifies the mask against connected components of exact solutes and trimmed lower-case paper identifiers across both primary releases. Each of 810 mixture solute strings and 1,115 source IDs appears in only one partition. This also isolates exact solute-specific systems and sweeps. The same **solvent pair** can recur for different solutes. No pure-table response enters fitting. Alias, unobserved form, pressure, repeated article and laboratory effects remain possible. A conditional query discloses the two pure endpoint x values in its own article, for the same solute, exact kelvin, named solvent pair and composition basis. All interiors of a held-out sweep remain hidden. The blind comparator uses training labels only. The endpoint-conditioned task cannot establish accuracy for a target without measured endpoints.

## Results

All errors are in log10 mole fraction of solute. The two columns distinguish initial **solvent-only composition** bases. Differences between columns also reflect cohort differences. See [machine-readable results](mixture_prediction_benchmarks.csv).

| Quantity | Mass basis | Mole basis |
|---|---:|---:|
| All blind test interiors | 12,954 | 14,043 |
| Blind global median MAE | 0.956 | 0.854 |
| Blind pair median MAE | 0.907 | 0.865 |
| Endpoint-eligible test interiors | 7,088 | 8,310 |
| Eligible test components / solutes / systems | 40 / 46 / 122 | 52 / 62 / 173 |
| Blind pair median MAE on eligible rows | 0.879 | 0.857 |
| Linear x MAE | 0.366 | 0.252 |
| Linear log10 x MAE | 0.365 | 0.330 |
| Residual with T MAE / RMSE | 0.234 / 0.337 | 0.219 / 0.332 |
| Residual without T MAE | 0.234 | 0.219 |
| Residual with T mean / worst component MAE | 0.264 / 1.784 | 0.196 / 0.893 |
| Test rows from pairs absent in conditional training | 723 | 2,135 |
| Residual with T MAE on those rows | 0.171 | 0.151 |
| 90% simultaneous radius in log10 x | 1.294 | 1.237 |
| Observed component coverage | 92.5% | 94.2% |
| Enhancements detected / measured | 35 / 223 | 4 / 872 |
| Total predicted enhancements | 147 | 12 |

The correction with explicit reciprocal T performs slightly worse than its prespecified ablation (0.23374 vs 0.23357 mass, 0.21930 vs 0.21921 mole). Both models receive endpoint values measured at the target temperature. This does not test thermal extrapolation. Group maxima over 39 mass and 30 mole calibration components yield wide 90% intervals, about a factor of 20 and 17 respectively in either direction. Coverage is descriptive under exchangeability assumptions. The worst-group errors and failure to flag most measurements above both endpoints by 0.1 log unit make a composition optimum unreliable. These event counts refer to rows, not independent maxima. Unseen-pair errors are from a selected subset, not an unseen-solvent experiment. No statistical superiority claim.

## Method and limits

With a and b the pre-solute solvent fractions, u and v the pure endpoint log10 x at T kelvin, the log-linear reference is au + bv. The pooled correction adds 4ab(298.15/T) times a learned polynomial given in the protocol. The product forces endpoint agreement. The model draws on the structure of [Jouyban–Acree correlations](https://doi.org/10.1007/s10765-022-03061-6) and [isothermal mixture fitting](https://doi.org/10.1208/s12249-021-02192-7). It is an empirical adaptation, without activity coefficients, phase-stability tests, or a Gibbs–Duhem guarantee. It cannot distinguish polymorph transitions, solvates, degradation, kinetic limits or miscibility gaps. The valid research domain is measured binary solution compositions and temperatures within the release (252.55–383.15 K overall) under matched endpoint conditions. Do not extrapolate to process temperatures or assume a solvent is safe.

Separate row-weighted fits use double precision, unit ridge penalty and a checked Cholesky solve. [Parameters](models.json) follow the protocol's feature order. The median fallback uses all eligible training interiors for that basis, including for matched blind predictions. The CSV train column denotes partition size within the reported cohort. Linear blends fit no parameters. Seen pair counts refer to the full masked training partition for medians and linear references, and the matched training partition for residuals. The blind enhancement diagnostic compares a blind x prediction to measured thresholds post hoc. It is not deployable without those endpoints.

Do not interchange mass and mole fractions. With verified molar masses the solvent-only mole fraction would be (a/M_A)/(a/M_A+b/M_B) for mass inputs. This evaluation makes no such conversion. Every input validates the simplex to 1e-8 and retains paired identities when sorting. Predictive calls reject basis mismatches, invalid x, nonfinite outputs and nonphysical back-transforms. The benchmark retains finite untruncated log errors and observed zero invalid test predictions. All 72,555 eligible rows gave identical features and baselines under exchange. Tests also cover 1,001 fraction points under each basis and thermal setting, endpoints, invalid inputs and analytical midpoint tolerance 1e-14.

## Replay and next gate

Run `bash experiments/binary_mixtures/replay.sh` from the repository root. The replay checks frozen inputs and verifies outputs against hashes. Three tests and strict Clippy passed. A shared-host release run took 0.53 s with 180,712 KiB peak RSS for reading both sources, partitioning, fitting, evaluating and writing. No speedup claim. [Predictions](conditional_test.csv) link to the original CSV by one-based data ordinal. Any new correction should face a new locked panel of solutes with documented form, uncertainty, miscibility and independent experimental composition sweeps, reporting event recall, precision and regret against a fixed laboratory grid.
