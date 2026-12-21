# What a confirmation protects

For a saturated hot feed set r=x/(1−x). The equilibrium fraction recovered after cooling is max(0,1−r_cold/r_hot) at full loading. Increase cold or decrease hot to get the least recovery over a physically valid rectangular set. Gross demand per recovered mass increases as recovery falls. Workbench supports user-defined loading and separately checks maximum charge and inventory. None of these numbers is plant yield.

The [stress replay](../../benchmarks/phase_4e/menus.csv) uses 237 fixed menus in 160 components, 189 with an exactly feasible option at a 75% floor. Select the highest forecast first. Test the checked hot and cold log measurements with equal opposite padding. Count invalid selections among selections and valid retention among truly feasible menus. No independence of hot and cold errors assumed.

| One paired check | Zero margin | .025 margin per endpoint | .050 full margin |
|---|---:|---:|---:|
| Invalid under optimistic +.05 hot and −.05 cold | 15/201 | 9/193 | 0/184 |
| Retained on exact readings | 187/189 | 173/189 | 154/189 |
| Retained under adverse signs | 155/189 | 142/189 | 127/189 |
| Invalid with half-sized cold entry | 41/228 | 38/225 | 34/220 |

The half margin gives 4.66% [2.17,7.66] optimistic violations and 91.53% [87.50,95.33] exact retention. These are different scenarios, both intervals cross their thresholds, and the smaller box fails to protect the registered ±.05 range. Under adverse signs retention is 75.13%. No repair of the full-box gate. The common +.05 shift retains 171/189 under the half margin. Mistyped units overwhelm every margin.

These are deterministic sensitivities. No assay-specific joint distribution supports a chance constraint, Monte Carlo probability or expected plant cost. Require a measured paired error distribution including bias, correlated preparation and method effects, signed-off loading, inventory and phase checks. Preserve exact unit validation and point Pareto inspection. No automatic half margin.
