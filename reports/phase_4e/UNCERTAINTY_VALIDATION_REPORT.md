# Could an interval or a set support action?

For component g take the largest absolute calibration error divided by the row scale. Use rank ceil(.90(n+1)) among the n component maxima. Test simultaneous inclusion of all relevant observations per component. The estimated coverage is a historical fraction. Exchangeability across future laboratories is unverified. Full width .60 log is an exploratory maximum, about a factor two each way. Customer approval is missing.

| Task | Complete groups | Mean full log width | Action |
|---|---:|---:|---|
| Historical cold series | 136/151 | .549 | Await approved width and prospective evidence |
| Blind plain | 91.09% | 5.082 | Abstain |
| DSC joint | 89.53% | 4.027 | Abstain |
| Broad plain GP | 94.58% | 4.125 | Abstain |
| Broad contrast GP | 89.66% | 3.856 | Abstain |
| Mole endpoints | 94.44% | 2.165 | Abstain |

Blind calibration uses 254 components versus 247 evaluated. Scaling by .15 plus seed dispersion worsens mean width for the plain model to 5.762. All pure prediction rows fail the width cap, so accepted MAE is undefined. Rejected MAE equals overall MAE. Family [proxy strata](../../benchmarks/phase_4e/coverage.csv) are descriptive. No claim of conditional coverage. [Calibration table](../../benchmarks/phase_4e/calibration.csv) separates terminal spread from concentration error. Broad GP uses its own conditional scale. A small spread is no substitute for replication.

## Decision sets after seeing historical errors

Calibrate the predicted gap from the forecast top to the first true winner, taking component maxima. Keep all candidates inside this cutoff. Of 32 fixed arms none simultaneously retains the winner across ≥90% of groups and removes half the candidates on average. With six queries and one reference the ranking model keeps 4.930, misses 39 of 1,520 leaders, and covers 91.61% of groups. Just 59 singleton sets yield 52 hits. The plain model keeps 5.220 and covers 92.31%. With three queries plain misses 37 of 2,367, removing just 10.36%. [Complete results](../../benchmarks/phase_4e/sets.csv). Singleton rates are descriptive and carry selection risk.

Separate measurement variation, model error, shift and irreducible missing state. The observed replicate SD in K does not calibrate concentration or hot–cold covariance. Numerical tolerances explain neither multi-log residuals nor method bias. Require independent group calibration under actual batch, family, reference budget and assay conditions. Until then return INSUFFICIENT EVIDENCE.
