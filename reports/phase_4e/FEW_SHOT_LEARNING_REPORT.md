# Conditioning with measured solvents

Use a fixed query triplet. Each reference contributes measured minus prior log x from the same panel. The [Gaussian update](../../crates/review/src/condition.rs) transfers a correlated shift through Kqr (Krr + noise I)⁻¹ times the residual vector. The constant part explains shared offsets. Similarity terms allow changes in order. The comparison retains historical ordering and budgets. Offset, nearest, affine and other comparators are preserved in [the preceding experiments](../../benchmarks/phase_4bcd/conditional.csv).

| References | Contrast GP MAE on fixed 258 | Best-solvent hit |
|---:|---:|---:|
| 0 | .59262 | .6550 |
| 1 | .27581 | .6473 |
| 2 | .22776 | .6783 |
| 3 | .20173 | .7016 |
| 5 | .18450 | .7364 |
| 10 | .18241 | .7713 |

These unusually rich panels span only 33 components. One anchor cuts error by more than half while hit falls slightly. The broader one-reference population has 2,367 panels in 203 groups. Winner + GP .41087 versus .45089, a reduction .04003 [ .02540, .05525 ] in the independent numerical recheck. This misses .40. Contrast + GP .39917, reduction .05172 [ .02726, .07606 ]. Its absolute interval [.35635,.44329] spans the target. Adaptive contrast .39723 is a secondary sensitivity only.

Adaptive nearest weight equals maximal reference similarity times k/(k+1), with complementary GP weight. On ten references the historical half blend gives .19059, contrast half .16977 and adaptive .17134. Contrast half difference [−.04387,+.00425] includes zero. Adaptive top hit .7907 versus contrast half .7868 is inconclusive. Keep the full [budget grid](../../benchmarks/phase_4e/shots.csv) and [paired recheck](../../benchmarks/phase_4e/paired.csv). No switch based on these outcomes. Future site transfer needs independent complete screens, campaign identity, error models and actual acquisition costs.
