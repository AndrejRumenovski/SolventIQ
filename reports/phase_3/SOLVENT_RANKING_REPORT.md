# Choice quality on six unknown solvents

Three-query top-three and top-five are tautologies. The extension holds six solvent outcomes back and requires at least one other candidate. This leaves 1,520 panels, 143 components. Pair and list models use standardized descriptors and equal training panel weight. For pairwise logistic loss the model learns signs of score differences. The list loss places softmax probability on joint true maxima. Their 25 linear coefficients have less capacity than the nonlinear blend. This tests concrete alternatives, without identifying the isolated effect of the loss.

| Score | k | Best | Top 3 | Top 5 | Pair accuracy | Spearman | Regret |
|---|---:|---:|---:|---:|---:|---:|---:|
| Blend | 0 | .422 | .771 | .943 | .670 | .417 | .294 |
| Pairwise | 0 | .287 | .703 | .888 | .599 | .260 | .432 |
| Listwise | 0 | .388 | .755 | .922 | .586 | .218 | .395 |
| Gaussian | 1 | .425 | .765 | .941 | .671 | .420 | .297 |

Regret is log10 x best minus chosen. Near-hit within .05 is .474 for the blend and the updated Gaussian. Each exact true maximum counts, last panel index wins forecast ties, true ties excluded from concordance, predicted ties half credit, average ranks for correlation, undefined correlations excluded. Against the blind blend the paired hit intervals are [−.182, −.083] pair and [−.111, .001] list. The one-reference Gaussian vs the same-reference offset has [−.014, .013]. No evidence to replace the control.

These historical panels test concentration only. They lack verified compatibility. A high-x solvent may give poor recovery or fail a site screen. The review engine applies restrictions before computing outcomes, leaves comparisons in declared order and has no automated winner. For truly eligible alternatives retain Pareto comparison of lower gross charge and higher recovery. Do not invent cost weights or calibrated best probabilities. The existing Pareto and dominance code is in crates/optimization. Customer utility learning awaits real trade-offs.
