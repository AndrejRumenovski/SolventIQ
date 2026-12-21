# Information from fusion measurements

Keep the same equilibrium, XRD and DSC mask. The ideal reference assumes ΔCp = 0 and a pure solid. The residual learner predicts log x minus log ideal activity. The joint learner appends ideal log activity, Tm and fusion heat to the molecular vector and learns the full target. It can downweight suspect thermal information. Rows with missing properties cannot benefit.

| Historical 9,238 rows, 86 components | MAE |
|---|---:|
| Ideal alone | .70437 |
| Neural chemistry only | .60679 |
| Ideal plus learned residual | .57571 |
| Prior physical residual | .51345 |
| Joint measured inputs | .47171 |

The matched joint versus prior residual difference is −.04175 [−.09952,+.02056]. Development on 7,731 rows and 76 groups had .62134, .59141 and .51430 for control, residual and joint. Joint training uses 21,965 observations, 209 groups and 2,017 parameters per seed. Ten raw estimates were outside physical support. Calibration misses the target even at a full width of 4.027. This does not qualify a blind model.

An effective residual contains activity, measurement bias, solid mismatch and approximations to thermal properties. It cannot identify an experimental activity coefficient. The one-reference results in the [conditioning report](FEW_SHOT_LEARNING_REPORT.md) use their own information budget. Do not silently add DSC properties. [SolProp](https://zenodo.org/records/5970538) separates measured and computed solvation quantities. Linking gas/liquid free energy to the solid target additionally needs consistent standard states, temperature and solid free energy. Further transfer requires compatible compound and form attribution, rights and independent assays.
