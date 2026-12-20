# Choosing a solvent under a recovery constraint

**Recommendation.** Test a measurement worksheet against the current laboratory process before pursuing standalone optimization. With the same two warm measurements, a direct-temperature worksheet made fewer infeasible choices at all three thresholds. The reciprocal-temperature curve found more exact optima but did not demonstrate reliable superiority at the illustrative central threshold. Neither candidate ranking authorizes laboratory or plant use.

## What was optimized

[Protocol O1](protocol.md) was fixed after seeing P1c and C1 aggregate results. It keeps every one of the 411 P1c panels of at least three identified solvents for the same publication, solute, form label and exact hot and cold temperatures. Those panels cover 334 connected components. A blank form label does not establish a common solid form. The complete solvent lists and temperature windows are conditioned on what authors chose to report. The endpoint values are literature observations, not a manufacturing validation.

With saturated hot feed and one mole of solute, the solvent charge in moles is n = (1 − x_hot)/x_hot. Nonnegative potential is r = max(0, 1 − n x_cold/(1 − x_cold)). Gross solvent charge Q = n MW_solvent/(r MW_solute) in kg solvent/kg dry equilibrium crystals. Both molecular masses are A05 estimates in g/mol. A zero r has undefined Q and no admissible product. Use double precision, 0 < x < 1, positive finite masses, fixed total solvent, no workup losses, no degradation, unchanged solid, no solvate, no other phase. These assumptions exclude kinetics and net solvent recycle. Q does not estimate solvent expense, waste or embodied carbon.

Minimize Q over the finite list subject to r ≥ floor. Compare 50%, 75% and 90% floors as hypothetical sensitivity scenarios. With both objectives, one candidate dominates another if r is at least as high and Q no larger, with a strict improvement in at least one. Enumerate the frontier by pairwise comparisons in O(n²) per list, retaining exact ties. The single-floor ranking sorts feasible candidates in O(n log n), with lexical SMILES as the deterministic tie breaker. Historical projections and oracle outputs come from separate arrays. Oracle values are used only to score and reconcile, never to select a candidate. The true optimum is defined only within the observed list, using measured hot and cold values. A matched optimum tie earns a hit.

The Rust site path requires explicit safety, compatibility, environmental and process permissions plus a qualified kelvin envelope for every candidate. Missing or negative decisions exclude candidates. The site path rejects the ungated hot-only control. No input here carries the required approvals. All ranking results use the isolated historical mode. Neither this code nor linked sources can supply process-specific clearance. Incorporate actual pressure, flammability and stability windows, allowable residuals, site policy, cost, hazard and downstream limits with qualified reviewers before any pilot. Keep unacceptable substances out of optimization rather than assigning them a favorable tradeoff weight. A12 heat accounting requires actual effective heat capacity and release per mole. These data, tariffs, equipment constraints and mass recycle were unavailable and therefore do not enter Q.

## Central scenario, 75% minimum equilibrium recovery

361 panels contained at least one measured feasible solvent. A choice below threshold counts as a violation, including panels with no true feasible solvent. Top-1 and top-3 hits use all 361 feasible panels including abstentions. Results for 411 total panels follow.

| Rule | Choices | Violations | Feasible panels skipped | Correct minimum Q | Top 3 contained minimum Q |
|---|---:|---:|---:|---:|---:|
| Middle held constant | 84 | 0 | 277 | 30 | 32 |
| Reciprocal-temperature extrapolation | 364 | 50 | 5 | 298 | 335 |
| Conservative cold upper bound | 224 | 0 | 137 | 92 | 98 |
| Highest predicted r at the same floor | 364 | 12 | 5 | 94 | 189 |
| Lowest hot charge per kg feed, no floor prediction | 411 | 218 | 0 | 186 | 276 |

The two-point method finds the best Q in 82.55% of feasible panels, with 92.80% top-three recall. Only 314/364 choices actually meet the floor. In 68 panels where all five rules made feasible choices, median Q for maximum recovery was 4.95 times the true minimum, versus 1.00 for the point curve. This restricted comparison can favor easy cases. Across its own valid choices the maximum-recovery median excess was 159%. This answers a different question from the tied maximum-recovery rankings in P1.

For uncertainty, replace the cold log10 x estimate with its upper P1c calibrated value, +0.282695 log units. At fixed hot value Q increases as cold solubility rises, so one endpoint gives the worst r and Q within this interval. At or above x_hot use zero r without evaluating an invalid mole fraction. This is a single-input stress test. The bound ignores hot-measurement uncertainty and phase changes. Zero observed violations among 224 choices cannot imply guaranteed feasibility. It missed 137 feasible panels by abstaining. At 90% it fails once in 71 selections. At the 50% and 90% floors, reciprocal extrapolation hits 384/408 and 114/157 optima with 8/408 and 46/169 violations among its respective selections.

The measured Pareto frontiers contain 1,356 candidate occurrences across panels. The point curve identifies 1,183 of these in 1,348 predicted members, giving 87.76% precision and 87.24% recall. Middle-only gives 89.91% and 84.07%. Conservative propagation gives 87.62% and 76.18%. Counts are pooled candidate occurrences, with dependence within chemical families.

## Post hoc checks and limitations

[O1b](retrospective_screening_experiments/stress.md) finds a median 1.74 percentage point deficit among the 50 reciprocal-rule violations at 75%. Five shortfalls exceeded 5 points, with the worst at 11.69. Its top-1 advantage over the hot-only proxy is 31.02 points with a descriptive interval from 25.40 to 36.59. The hot-only proxy uses less information.

[O1c](retrospective_screening_experiments/direct.md) gives both methods the same middle and hot measurements. For y = log10 x, extrapolate y_c = y_m + (y_h − y_m)(z_c − z_m)/(z_h − z_m) using z = T or z = 1/T, with T in kelvin. Each rule applies its own estimated floor. Direct T finds 289/361 optima at 75% and has 28 violations among 354 choices. The reciprocal rule gains 22 hits and loses 13, with a net +2.49 percentage points. A 10,000-draw bootstrap of the 297 feasible connected components gives a descriptive 95% interval of −0.83 to +5.77 points. The paired comparison is exploratory because this control was added after seeing O1. At 90%, the reciprocal rule gains 12 hits but incurs 46 violations versus 12 under direct T. No credible choice can be made without agreeing the cost of a violation, abstention and extra measurement.

## Algorithm selection and next test

| Approach | Decision and evidence |
|---|---|
| Grid or finite enumeration | Exhaust the observed list. No interpolated chemical identity or mixture composition. A sparse grid over temperature can miss transitions. |
| Constrained and multi-objective optimization | Inspect Pareto membership and use explicit floors. [Hybrid crystallization design](https://doi.org/10.1021/acs.oprd.0c00516) couples solvent assignment, phase models and process restrictions. Fixing temperature can exclude good options. |
| Gradient search | Use only for continuous variables inside a verified homogeneous region. Check finite-difference gradients, bracket phase events and compare multiple starts against enumeration. Discrete identities and a threshold discontinuity have no reliable global gradient. |
| Bayesian optimization | Potentially useful when permitted experiments are costly. [Parallel hypervolume improvement](https://papers.nips.cc/paper_files/paper/2020/file/6fec24eac8f18ed793f5eaad3dd7977c-Paper.pdf) provides an acquisition method. [Catalysis precedent](https://doi.org/10.1039/C9SC01844A) concerns a different physical target. Uncalibrated joint response uncertainty prevents responsible deployment here. |
| Active learning and experimental design | Compare coverage of the feasible frontier under equal assay budgets against direct T, expert choices and uniform allocation. [Constrained solubility design](https://www.sciencedirect.com/science/article/abs/pii/S0263876222006931) motivates feasibility regions and sequential experiments. P4 shows broad interval width alone has little decision advantage. |

Before any field test, require independent batches with verified phase and impurity data, agreed violation tolerance and a customer-approved feasible list. Lock both worksheet and model before seeing the new cold results. Reproduce the same list, experimental budget and temperature limits for both. [Crystal habit and phase limitations](https://pubs.acs.org/acsodf/article/5/2/1068/536207/Reproducible-Crystallization-of-Sodium-Dodecyl) illustrate why a balance alone cannot settle the choice.

## Reproduction

Run `bash research/optimization/retrospective_screening_experiments/replay.sh` from the workspace root. The script checks protocol and input digests, unit tests, Rust calculations and six output hashes. See [panel decisions](retrospective_screening_experiments/decisions.csv), [summary](solvent_ranking_benchmarks.csv), [frontiers](pareto.csv), [shortfalls](retrospective_screening_experiments/shortfalls.json) and [direct control](retrospective_screening_experiments/direct.json). Ordinals index P1c predictions starting at one after the header. The release run took 0.04 s and 5,268 KiB peak RSS in a single GNU time observation, including CSV parsing and output. No cross-language performance claim. Rust checks exact A12 solvent charge agreement and recovery to 1e−12 for all 3,951 test rows. Unit tests cover analytical ratios to 1e−12, ties, infeasibility, missing clearances, invalid inputs and upper-bound monotonicity.
