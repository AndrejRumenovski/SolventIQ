# Measured composition profiles

Use y = log10 xsolute and z the solute-free fraction of solvent A. Endpoints (0,b) and (1,a) remain measured. Evaluate a natural cubic spline in z by a tridiagonal solve with zero end curvatures. This equals interpolating deviations from the endpoint line then adding it back. The segment control uses exactly the same observations. Choose nearest unused fraction to j/(k+1) in canonical solvent order. Anchor tests include endpoint equality and reversed coordinates. Solvent exchange is conditional on the same physical anchor set. No homogeneous-phase guarantee.

| Basis | Interior readings | Remaining rows | Groups | Segments | Spline | Spline true alerts / positive | False alerts |
|---|---:|---:|---:|---:|---:|---:|---:|
|Mole|0|5459|36|.30646|.30646|0/564|0|
|Mole|1|4718|36|.11227|.08708|386/474|35|
|Mole|2|3978|36|.06100|.05037|335/392|34|
|Mole|3|3239|36|.04419|.03035|287/319|18|
|Mass|0|10544|41|.36510|.36510|0/617|0|
|Mass|1|9253|40|.14248|.11523|202/564|112|
|Mass|2|7967|39|.07549|.06615|362/484|65|
|Mass|3|6708|39|.05141|.04001|345/438|30|

[Full results](../../benchmarks/phase_4bcd/profiles.csv). No nonnegative raw spline outputs observed on these grids. For k=2, paired spline minus segment MAE −.01063 [−.01526, −.00641] mole, −.00934 [−.01584, −.00470] mass. Grid peak metrics include known endpoints and anchors, so hit can be high even with poor hidden enhancement detection. At two, mole peak position error .0193, magnitude .00934, hit .873. Mass .01696, .00880, .860. Hidden positives exceed best endpoint by .10. Precision uses TP/(TP+FP) and false-positive rate uses FP/negative count. Zero alerts leave precision undefined.

With one observation an even simpler z(1−z) excess term achieved .08685 mole and .11494 mass. Historic mass one-RK-GP .09403 remains stronger numerically. Original endpoint regressions .190995 mole and .203859 mass, forest enhancement recall/precision .629/.405 and .329/.326, remain failed. Profiles with additional measurements cannot rescue these gates. No continuous optimizer, ternary transfer or phase assertion.
