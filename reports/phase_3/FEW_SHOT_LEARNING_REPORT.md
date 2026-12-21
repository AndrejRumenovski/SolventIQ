# How much can a reference tell us?

Holding the *same three hidden queries* fixed is essential. Per panel we reserve them first, select a reference by total posterior variance removed across the queries, then reveal only that reference. This policy adapts to available solvent identities and prior covariance. Its order does not depend on measured y. The engine never sees hidden y. The retrospective harness and scoring process do share storage.

| k | Available panels / components | MAE | Hit | Fixed MAE | Fixed hit |
|---:|---:|---:|---:|---:|---:|
| 0 | 2367 / 203 | .7499 | 55.0% | .5803 | 54.7% |
| 1 | 2367 / 203 | .4509 | 55.0% | .3169 | 56.2% |
| 2 | 2104 / 189 | .3872 | 59.2% | .2632 | 62.4% |
| 3 | 1763 / 162 | .3367 | 60.9% | .2356 | 66.7% |
| 5 | 1313 / 129 | .3166 | 62.1% | .2189 | 66.7% |
| 10 | 258 / 33 | .2180 | 67.8% | .2180 | 67.8% |

The fixed population always has 258 panels from the same 33 components and at least 13 candidates. Everyone pays k values per panel. These represent data reveals rather than measured labor. The changing denominators prevent a general two-shot qualification. The 0.40 objective applies to one broad reference. No inference about new laboratories, customer shifts, or performance after training on private data.

**Separating effects.** Giving a common offset one reference reduces broad row error to .4754. The Gaussian update adds a component-average −.01652 [−.02678, −.00534] against that offset. Hit change +.00117 [−.01157, .01307]. Random hashed first reference with Gaussian correction costs .5355. The original five orderings are fully replayed in Phase 2 final/learning.csv. At two available references, offset, affine, similarity weighting, nearest and Gaussian cost .4393, .4217, .4151, .3947 and .3872. At five, nearest .3105 edges Gaussian .3166 on MAE while hit .613 trails .621. No consistent complex winner. Use simple temperature analysis in the workflow.

**Equation.** For solvent vectors u,v use K=.42+.19 exp(−.22 d²)+.09 J, J the 2048-bit Jaccard, d Euclidean after dividing by [100,7,1,2,40,2,3,1]. The intercept acts as a shared random effect. Each residual innovation updates the mean by K[:,j]/(K[j,j]+.0324) times the innovation and subtracts the outer product of that gain and the original column from K. Noise variance is assumed. Similarity weighting uses K−.42. Affine shrinks a slope correction with penalty .3. The .0324 is not measured precision. Log outputs are capped at −1e−10 for scoring, with raw predictions retained. No models selected on this evaluation.

The independent historical solver plus new trace comparison recover the previous posterior. The library accepts preverified solvent IDs and typed features within a single declared panel. It does not independently resolve compounds or check site membership. Keep it in research. Validation on 97 unseen-scaffold components gives .4405 at k=1. Scaffold novelty is only a proxy for a new family. No meta-learning claim.
