# Learning differences between solvents

Train on intact panels. The rank gradient applies logistic pressure in the correct direction when measured candidates differ by more than .10. The contrast penalty instead subtracts the panel mean error before penalizing discrepancies. A uniform offset can greatly reduce concentration error while leaving every ordering unchanged.

| One reference, three hidden | First | Pair accuracy | Order correlation | Mean log regret | Near-tie wins / 1,156 |
|---|---:|---:|---:|---:|---:|
| Historical GP | .5501 | .6751 | .3857 | .1985 | 574 |
| Locked direct GP | .6303 | .7310 | .5002 | .1549 | 611 |
| Contrast GP | .6472 | .7433 | .5249 | .1443 | 628 |
| Ranking GP | .6557 | .7533 | .5439 | .1409 | 645 |

Ranking minus historical first hit +10.56 points [6.38,15.02] on resampling components. Contrast improves +9.72 [5.23,14.29]. The smaller difference against the stronger current regression controls has no established superiority. Objectives were compared as registered secondary arms. No combined selection after evaluation.

On six hidden candidates and one reference, 1,520 panels in 143 groups, top one/three/five for historical GP are .425/.765/.941. Rank GP gives .572/.859/.964. Log regret drops .297 to .164. Top-three among three is tautological. Pair checks omit exact truth ties and count prediction ties half. Correlation uses stable ordinal ranks, including tie order. First-hit credit goes to any measured maximum. Regret is measured log x of the leader minus that of the chosen candidate. No molar recovery interpretation. See [all results](../../benchmarks/phase_4e/shots.csv) and [set analysis](UNCERTAINTY_VALIDATION_REPORT.md).
