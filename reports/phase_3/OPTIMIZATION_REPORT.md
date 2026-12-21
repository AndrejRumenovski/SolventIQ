# When to request confirmation

237 historical menus from 160 components, 189 feasible. A saturated hot feed, constant solvent and unchanged solid are assumed. Set q=x/(1−x), loading f on saturated molar ratio, R=max(0,1−q_c/(f q_h)). Gross solvent per product is (MW_solvent/MW_solute)/(f q_h−q_c) when R>0. For each menu choose minimum predicted gross subject to R≥.75. Calculations have no site approval and no actual isolated yield.

| Strategy | Cold checks | Failed / selected | Valid / 189 | Minimum gross hits |
|---|---:|---:|---:|---:|
| Direct worksheet | 0 | 19/181 | 162 | 147 |
| Add .05 margin | 0 | 1/152 | 151 | 108 |
| Check highest, update all scores by replacing only revealed values | 237 | 15/188 | 173 | 156 |
| Require confirmed highest | 237 | 0/187 | 187 | 63 |
| Require confirmed lowest predicted gross | 237 | 0/173 | 173 | 156 |
| Gross first then highest, confirmed only | 456 | 0/186 | 186 | 171 |
| Highest first, confirmed only | 456 | 0/189 | 189 | 88 |

Each row also uses 3,604 warm-anchor slots. Checks are perfect reveals, including forced checks on otherwise unattractive menus. The zero-check gate remains failed. Component bootstrap 95% risk intervals are 6.21–15.34% direct and 0–2.19% margin. Margin retention 72.94–85.99%. Confirmation is an **information extension**. Highest confirmed with one check retains 98.94% [97.31,100], gross confirmed 91.53% [87.38,95.52]. At 20% checks gross confirmation retains 98.41% [96.36,100]. Good feasibility can hide high gross burden. Relative excess is heavy-tailed. Do not turn minimum counts into money.

Confirmed-only zeros follow mechanically from revealing the scoring truth. A bootstrap of identical zeros gives [0,0] and carries no assurance about future errors. As a sensitivity only, a zero-event one-sided 95% upper bound under independent Bernoulli selected groups is 1−.05^(1/132)=2.24% for highest first. This is a different group-level estimand. Under an illustrative +.05 log perturbation of the scored cold values after fixing decisions, 13/187 fail. No measured assay uncertainty justifies this perturbation as a probability model.

Robustness in the library uses externally supplied simultaneous rectangles, adverse cold and hot corners and gross capacity. A confidence statement about two independent endpoints cannot supply a joint menu bound. No chance constraint, operating cost or Pareto preference authorized. Without inventory, window, compatibility and actual charge data this is a review exercise. See decision.json and diagnostics.json. No automatic choice.
