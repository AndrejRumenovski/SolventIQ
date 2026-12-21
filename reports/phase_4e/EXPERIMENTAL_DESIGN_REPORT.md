# Which solvent to confirm next

The action is one paired confirmation on a candidate. All policies use the same eligible menus, forecasts and check counts. The adaptive arm first checks highest predicted equilibrium recovery. When it passes, use predicted recovery plus .25 times capped absolute disagreement between the two temperature estimates to choose a rival. Otherwise take the next highest. This tests whether disagreement helps resolve the decision. It does not assume a probability distribution for assay errors.

| Two exact checks, zero padding | Valid / 189 | Best hits / 237 | Mean recovery loss among valid |
|---|---:|---:|---:|
| Highest first | 189 | 171 | .001290 |
| Adaptive | 189 | 170 | .001319 |
| Disagreement | 189 | 167 | .001897 |
| Recovery with demand penalty | 189 | 161 | .002865 |
| Pseudorandom order | 152 | 63 | .031671 |
| Fixed order | 157 | 45 | .034880 |
| Minimum gross | 128 | 53 | .038876 |

Every row consumes 474 checks. Random order is one deterministic hash ordering. One exact check highest-first uses 237 checks, 187 valid selections and 142 hits. A second confirmation adds 29 hits at that extra budget. Against the same two checks the adaptive delta is −.00422 [−.01364,0], missing the positive practical margin. The earlier [active policy](../phase_4bcd/SCIENTIFIC_ACCEPTANCE_MATRIX.csv) likewise lacked support. Regret conditional on valid decisions is subject to selection. Compare feasible exclusions alongside the demand and recovery columns in [all 210 scenarios](../../benchmarks/phase_4e/menus.csv).

No matched monetary cost file or calibrated joint distribution exists. The policies remain offline tests. Workbench shows evidence gaps and user-entered prices. It cannot recommend a laboratory experiment from these data. Future tests should enroll consecutive menus, lock both orders before any check, record time, consumables, phase failures, sample loss and repeat assays, then score with common total cost and simultaneous intervals including abstentions.
