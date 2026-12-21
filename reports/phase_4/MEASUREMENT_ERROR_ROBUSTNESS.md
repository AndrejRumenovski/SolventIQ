# Measurement stress • historical simulation
Protocol fixed at 687dc14. Use 1,802 rows from 237 previously examined menus, 160 components and 189 truly feasible menus. Highest historical predicted recovery chooses a single confirmation. Evaluate stored recovery at the original composition. Reused endpoints and stored outcomes prevent any prospective interpretation. No measured error probabilities. Detailed results and component bootstrap limits are in benchmarks/phase_4/robustness.csv.

| Perturbation | Failed / selected | Retained / 189 |
|---|---:|---:|
| Exact outcome used to certify itself | 0 / 187 | 187 |
| Cold suppressed 0.05 log | 8 / 195 | 187 |
| Both elevated 0.05 | 0 / 186 | 186 |
| Hot elevated, cold suppressed | 15 / 201 | 186 |
| Opposite signs | 0 / 155 | 155 |
| Missing by row ID | 0 / 150 | 150 |
| Cold halved by basis error | 41 / 228 | 187 |
| Temperature offset proxy | 6 / 193 | 187 |
| Conservative box on exact inputs | 0 / 154 | 154 |

Optimistic errors gave 7.46% invalid with descriptive 95% limits 4.26–11.24%. The conservative exact-input rectangle retained 81.48%, limits 75.00–87.57%. A zero-event empirical bootstrap cannot quantify unseen risk. Alternating errors and a three-replicate average produced 1/180 and 1/187 failures. These deterministic exercises use no empirical assay distribution. A direction shared by both endpoints largely cancels in dilute ratios. Opposing signs compound.

Audit found that the box calculation checked only the pessimistic corner. The optimistic hot value could exceed one. Reject the entire box when its upper endpoint leaves the domain. The preserved preaudit file gave 155 and 187 valid for box_exact and box_optimistic. The corrected counts are 154 and 184. The latter assumes an error exactly canceled by the chosen padding. No evidence for joint bounds in new laboratories. Both selection requirements remain unqualified.
