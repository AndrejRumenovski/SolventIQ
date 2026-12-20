# C1 | Recovery and solvent demand frequently disagree

**Decision.** Retain measured equilibrium mass balances as a research aid. Withhold process and solvent recommendations until candidate restrictions, solid identity and independent outcomes are verified. Neither equilibrium potency nor low solvent charge establishes usable yield, quality, safety, cost or customer demand.

## Cooling screen

The [BigSolDB 2.2](https://zenodo.org/records/22648301) P1c identified test set supplies 3,951 measured series in 350 connected groups. Read the [frozen cohort rules](../../benchmarks/frozen_protocols/transfer.md) and [identity amendment](../../benchmarks/frozen_protocols/transfer_identity.md). Only 570 test series have a nonempty form label. Treat the remainder as exploratory. The following statistics are series weighted.

| Quantity | C1 result |
|---|---:|
| Median nonnegative equilibrium recovery at saturation | 77.67% |
| Median at 80% of initial solvent-basis saturation | 72.08% |
| Zero theoretical recovery, saturated / reduced loading | 9 / 35 |
| Median gross solvent kg/kg theoretical crystals among 3,942 positive balances | 17.46 |
| Mean absolute deviation of 1−x_cold/x_hot from signed potential | 1.89 percentage points |
| Middle-point log10 x interpolation MAE from two measured extremes | 0.02805 |
| Signed range spans zero for ±0.05 log endpoint perturbations | 48 of 3,944 valid boxes |
| Perturbations crossing x = 1, rejected | 7 |

Among **408** panels with the same paper, raw solute, local label and temperature extremes, at least three solvents, and all positive equilibrium quantities, **355** selected a different solvent under maximum recovery versus minimum gross solvent mass per product. Molar masses are estimated by A05, with the same chemical identity limitations. Solvent selection needs multiple objectives as anticipated in [crystallization solvent design research](https://www.sciencedirect.com/science/article/pii/S0009250905007049). This comparison uses observations already available for all candidates and lexical ties. It measures objective disagreement, not prediction performance. Conditional interpolation within extremes is easier than predicting a cold endpoint.

## Antisolvent diagnostic

For [MixtureSolDB](https://zenodo.org/records/18660057) M1 matched test conditions, choose the more soluble pure endpoint as the hypothetical saturated feed, then account for dilution by the other component at the recorded isotherm. This is a constructed equilibrium path. Published interior points are saturation values rather than measured batch outcomes. Composition sweeps share endpoints and are dependent.

| Initial composition basis | Test interiors | Sweeps | Lower x than feed | Lower x but zero theoretical solids | Positive |
|---|---:|---:|---:|---:|---:|
| Mass, converted to solvent mole basis via A05 | 7,088 | 894 | 6,537 | 3,276 | 3,261 |
| Mole | 8,310 | 1,161 | 6,912 | 2,818 | 4,094 |

A solubility decrease alone misidentified roughly half of lower-x mass-basis observations and two in five mole-basis observations as potentially productive. No endpoint ties were present. Varying solvent inventory is an essential part of the balance. No phase-change or kinetic validation is available in this comparison.

## Verification and next gate

Run `bash research/crystallization/recovery_calculation_tests/replay.sh` from the root. Source and protocol hashes, five integration tests and output hashes are checked. Inputs and results reside in protocol.md, results.json, cooling.csv (1-based data ordinal into the identified P1 predictions file) and antisolvent.csv (1-based original mixture ordinal). Release run wall time 0.10 s and peak RSS 14,388 KiB on this host, single observed run. Maximum feed closure error was 2.22e−16 mol for the one-mole basis. Independent P1 signed potentials and C1 agree within 1.12e−16. Both use the same input measurements.

Analytical check with x_initial = 0.25 and x_final = 0.10 gives one mole of saturated feed solute in three moles of primary solvent and a final capacity of 1/3 mol, hence 2/3 recovery. Doubling solvent moles at the same final x leaves capacity for 2/3 mol, hence 1/3 recovery. These are synthetic verification cases. See [equations, references and limits](crystallization_science_review.md).

A future authorized, blinded validation should stratify new compounds and laboratories. Compare against the engineer's usual worksheet on identical candidate restrictions and assay budgets. Record mother-liquor concentration, gross and net solvent, phase identity before and after, assay-corrected dry product, wash loss, impurities, failed experiments, energy and timing separately. Report recommendation regret and actual isolation losses separately from the thermodynamic balance. A form change, nonclosure beyond analytical uncertainty or unexplained phase separation requires investigation before ranking.
