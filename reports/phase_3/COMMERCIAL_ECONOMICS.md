# Buyer and provider must both clear a hurdle

There is no verified project frequency, labor reduction, avoided experiment, incumbent site spend, repeat cost, downstream loss, support load or willingness to pay. The ledger has headers only by design. Use one row per reviewer, campaign and workflow, allocating shared assays once. Reconcile invoice and timesheet lines so that repeat and downstream increments exclude already counted time and materials. Until measured, assign zero saving to assays and avoided failures. All USD inputs below are illustrative assumptions based on or extended from the earlier scenarios, including the desktop fee. No modeled profit is revenue.

**Buyer.** If N campaigns save h net staff hours each at $85/hour, B=85Nh. Year-one adoption time o costs 85o. Break-even fee B−85o. At 25% target return ceiling B/1.25−85o. For N=40,h=3,o=10 the annual benefit is $10,200 and the ceilings are $9,350 and $7,310. At $12,000 the buyer loses 20.62% on fee plus adoption. At h=0 every scenario has a negative ceiling after adoption.

**Supplier.** Annual engineering $90,000, validation $27,500 and other fixed $22,500. Development and validation startup $126,000 + $35,000 plus $15,000 setup recovered over three years. Full annual burden $198,667. Sales time l at $90/h plus $1,000 per win, annual replacement probability r=.15 for licenses and 1 per one-off service. Variable cost V=90s+600+r(90l+1000) for support hours s. Margin (fee−V)/fee. Capacity floor(500/(s+rl)) assuming 500 founder hours after core work. Provider fee floor V + full burden/capacity. Full break-even customers ceil(full burden/(fee−V)) if positive. Steady-state capacity ignores ramp and correlated support incidents.

| Assumed offer | Fee | Buyer ceiling h=3 | Contribution | Full break-even / capacity | Floor |
|---|---:|---:|---:|---:|---:|
| Individual desktop | 1650 | 2108 | 158 | 1262 / 60 | 4804 |
| Site | 12000 | 7310 | 8078 | 25 / 14 | 18113 |
| Paid evaluation | 3500 | −306 | −1340 | none / 13 | 20122 |
| Per analysis | 1000 | 34 | −1410 | none / 55 | 6022 |
| Calibration | 18000 | 10880 | 10838 | 19 / 7 | 35543 |
| Enterprise | 30000 | 21080 | 19530 | 11 / 4 | 60137 |
| Narrow review site | 9000 | 15810 | 6765 | 30 / 30 | 8857 |

The narrow scenario needs 80 annual projects, six onboarding hours, 12 support hours and 30 acquisition hours per win. At least 1.75 net hours saved per project are needed for the assumed $9,000 fee at 25% ROI. At one hour the ceiling falls to $4,930. At 30 sites only about $4,283 remains annually after modeled full burden. Signing all 30 in year one would take 1,260 sales and support hours against 500 available. This is a qualification hypothesis with no ramp financing, retention or buyer evidence. Service and paid evaluation pricing would need separate value beyond hours on one project. See experiments/phase_3/economics.rs and benchmarks/phase_3/economics.csv for 28 scenarios, including 0/1/3/5 hour stresses. No launch.
