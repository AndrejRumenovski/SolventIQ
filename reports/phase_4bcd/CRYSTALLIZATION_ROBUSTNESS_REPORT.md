# Conditional margins and sensitivity

Closed cooling, loading one, 75% recovery floor. 237 historical menus from 160 components with 189 feasible. The replay recomputed saturated recovery max(0,(h−c)/(h(1−c))). A point test checks the observed pair. A joint box uses hot lower and cold upper limits and rejects x outside (0,1). Endpoints are perturbed together, with 0.05 log10 amplitude. Equilibrium recovery differs from isolated yield.

| Highest first | Checked candidates | Failed / selected | Valid / feasible |
|---|---:|---:|---:|
|Optimistic point|1|15/201|186/189|
|Exact box|1|0/154|154/189|
|Optimistic point|2|16/205|189/189|
|Optimistic box|2|0/187|187/189|
|Exact box|2|0/158|158/189|
|Adverse box|2|0/131|131/189|
|Cold conversion halved, box|2|33/222|189/189|

Baseline violation 7.46% [4.17, 11.05], exact box retention 81.48% [75.14, 87.12]. An optimistic box can cancel the exact simulated bias. That is not independent confirmation. A two-check box still lost 31 of the 189 feasible exact menus, and 58 under adverse bias. Single-case cost was not available. [Raw scenarios](../../benchmarks/phase_4bcd/checks.csv) include regret conditional on valid choices. The [replayed historical stress](../../benchmarks/phase_4/robustness.csv) includes missing readings, a 2 K shift and alternate signs. No empirical common-mode covariance or real repeatability law. Keep both gates open.

Workbench now distinguishes an upper charge from the point charge for admissible user bounds. In the synthetic water case a 3.45 kg cap passes 3.42285 kg point demand while a lower hot x=.049 permits about 3.496 kg. Report the sensitivity, flag inventory and request confirmation. No automatic recommendation or inferred confidence level.
