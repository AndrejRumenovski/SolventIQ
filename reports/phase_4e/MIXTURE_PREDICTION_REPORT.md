# Endpoints do not identify the interior

Start with endpoint-linear log x. Multiply a learned signed deviation by 4z(1−z) to recover pure limits. Canonical solvent order and reversal of z handle interchange. The basis flag distinguishes solvent-only mass and mole fractions. The network learns jointly on 42,638 interiors in 203 groups, 113 inputs, 3,681 parameters per seed. With internal measurements use segment interpolation of the remaining residual. Existing empirical, Redlich–Kister and spline controls retain their original masks. An arbitrary multiple of z(1−z) leaves both endpoints unchanged. A physical phase constraint or an interior reading supplies otherwise missing information.

| Basis | Interior readings | Hidden | MAE | Recall | Precision | Group coverage | Full width |
|---|---:|---:|---:|---:|---:|---:|---:|
| Mole | 0 | 5,459 | .22588 | .241 | .210 | .944 | 2.165 |
| Mole | 1 | 4,718 | .10800 | .707 | .725 | .861 | 1.258 |
| Mole | 2 | 3,978 | .06795 | .824 | .864 | .889 | 1.030 |
| Mole | 3 | 3,239 | .05149 | .853 | .872 | .944 | .761 |
| Mass | 0 | 10,544 | .21970 | .420 | .365 | .829 | 2.183 |
| Mass | 1 | 9,253 | .11576 | .480 | .644 | .875 | 1.682 |
| Mass | 2 | 7,967 | .07291 | .665 | .845 | .923 | 1.521 |
| Mass | 3 | 6,708 | .05618 | .765 | .875 | .923 | 1.486 |

Mole endpoint alerts capture 136 of 564 above best endpoint +.10 with 512 false positives, FPR .1046. Mean absolute peak location error .1283, height .0869, best grid hit .3657. Mass gives 259/617 with 450 false positives and FPR .0453. [Full diagnostics](../../benchmarks/phase_4e/binary.csv) include pair scores, raw failures and paired differences. [Alert intervals](../../benchmarks/phase_4e/alerts.csv) are wide. Two mass recall resamples contain no positives and are undefined.

The endpoint challenger loses to .19099 and .20386. At two anchors the simpler spline .05037/.06615 also wins. Membership changes with anchors. Never credit an observed interior as a forecast. Keep observed profiles and adjacent-segment visualization in Workbench. No inferred optimum, unseen phase certification or concentration confidence band. Acquire new full sweeps with phase checks and preassigned hidden peaks.
