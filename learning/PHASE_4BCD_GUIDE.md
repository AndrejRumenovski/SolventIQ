# Directing a solvent-screening research program

Read the lessons in order. Each follows a scientific question through representation, algorithm, mathematics, assumptions, architecture, hardware, tests, interpretation and a reusable prompt.

1. [What can the chemistry support?](phase_4b/LEARNING_GUIDE.md) Learn why an assay changes the permitted question and how to compare two corrections on the same panel.
2. [Where does time go?](phase_4c/LEARNING_GUIDE.md) Predict the real workflow gain from faster serialization and explain the difference between a kernel and an application.
3. [Who wins, on what population?](phase_4d/LEARNING_GUIDE.md) Reverse a leaderboard by changing weighting. Read a paired interval and decide which claims survive.

## Worked capstone • an inventory limit

```
assay → hot and cold x → charge and dissolved amount → inventory check
                    ↘ provided joint limits → limiting corners ↗
```

At saturation with 10 mol feed, xhot=.05, xcold=.01 and water at 18.015 g/mol, each mole of solvent supports .05/.95 mol hot solute. Therefore 190 mol of solvent suffice. Cold dissolved solute is 190×.01/.99=1.9192 mol. Equilibrium recovery is 80.81%. A 3.45 kg inventory admits the 3.42285 kg point charge. If hot x could be .049, the required charge rises to 3.49638 kg. The sensible output asks the scientist to verify availability and endpoint evidence. Neither the probability of the corner nor the isolated product mass follows from this arithmetic.

Reproduce this in the [synthetic project](../reports/phase_4bcd/USER_GUIDE.md). Change only the interpolation profile. An exact measurement must stay unchanged. Explain why ethanol can change and water cannot. Then compare the two scores for ten references and the separate one-reference population. In a review meeting, ask which observations are independent, which information the comparator received, which limits failed and what result would change the recommendation.

**Capstone prompt**

> On the bundled synthetic project compute point and bounded charge from the same unit-checked inputs. Preserve the untouched source, show the calculation and design one numerical counterexample. Time the complete review and test saved outputs after reload. State which evidence is still needed before acting on the result.
