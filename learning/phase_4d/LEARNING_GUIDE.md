# 4D • How to read a competitive benchmark

## 1–3 • Question, evidence and algorithm

Can a method rank three solvents better than an alternative given the same observations? Freeze row identities, query order, permitted references, units and temperature. Record unsupported systems for every method. Join on stable IDs and confirm each truth value. Keep possible training exposure visible.

```
24,129 historical rows → 21,037 compatible → 10,926 possible v1 hits
                      ↘ 3,092 excluded    ↘ 10,111 outside screen
2,367 query triplets   → 1,814 complete   →    861 outside screen
```

A comparison estimates a difference only for the population that passed its requirements. Calculate MAE, typical and worst component error, hit and regret. Pair each method's loss on the same units. Resample entire components to preserve correlations within a paper or chemistry family.

## 4–6 • Intuition, design and assumptions

Consider 100 rows in paper A and one row in paper B. Hypothetical absolute errors for two methods are .1 vs .2 in A and 1 vs .1 in B. The first method has pooled MAE 11/101≈.109, the second 20.1/101≈.199. Give each paper equal weight and the results reverse to .55 vs .15. Both calculations are valid for different questions. State the weighting before comparing.

For true values [−1.00, −1.02, −3.00], selecting candidate two loses .02 even though a hit is lost. Selecting three loses 2.00. For a real crystallization choice, calculate floor violations and utility separately from this concentration regret.

## 7–9 • What breaks, implementation and hardware

An unflagged source can still have been seen by a pretrained model. Converting molarity requires a defensible convention. Reversing a training approximation only reconstructs that convention. The external Python driver stays isolated from Rust release code. Cached molecular descriptors reduce one time component and make direct process comparisons invalid. Control cores, GPU transfers, cold starts, input preprocessing, precision and output before using a speed ratio.

## 10–12 • Checks, judgment and prompting

Reconstruct external model predictions with a second formula. Compare published units, source revision, four checkpoint hashes and coverage. Check whether a result survives a different exposure screen. FastSolv led on the complete triples. The difference for the stronger SolventIQ control on the 861 filtered panels spans zero. Failure to reject zero cannot prove equivalence. The worksheet comparison establishes arithmetic agreement only, because it supplied different reports and no human timing.

**Try this prompt**

> Before scoring, name the exact shared target and the best equal-input comparator. Show exclusions for both sides. Report row and component-weighted results, complete-panel hit and regret with paired intervals. Preserve overlaps and failed conversions. Separate external software that was actually run from documentation-only comparisons.

[Competitive matrix](../../reports/phase_4bcd/COMPETITIVE_SUPERIORITY_MATRIX.csv) · [Course overview](../PHASE_4BCD_GUIDE.md)
