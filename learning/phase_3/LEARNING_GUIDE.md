# Supervising scientific AI work • Phase 3

Start with the decision that can go wrong. Ask the coding agent to preserve the information available at the instant that decision would have been made. Only then specify a model. Read each lesson alongside the corresponding report in reports/phase_3.

1. [Observations and independence](01_data.md) — what was actually measured?
2. [Controlled feature comparisons](02_features.md) — what changed in a model?
3. [Conditioning](03_conditioning.md) — what does one reference buy?
4. [Ranking](04_ranking.md) — what did the user need to choose?
5. [Physics and mixtures](05_physics.md) — what can the equations support?
6. [Uncertainty](06_uncertainty.md) — can the user act at this width?
7. [Decisions](07_decisions.md) — what did confirmation cost?
8. [Workflow engineering](08_workflow.md) — what should the program refuse?
9. [Verification and performance](09_verification.md) — what would falsify the claim?
10. [Economics and governance](10_business.md) — who benefits and who bears cost?

```text
Question -> permitted data -> frozen inputs -> fit or calculation
                                  |                    |
                        hidden outcomes          prediction file
                                  |                    |
                                  +----> audit <-------+
                                           |
                          uncertainty + cost + permissions
                                           |
                                   use / narrow / stop
```

**Reusable supervision prompt.** Define the decision, unit and permissible evidence. Freeze identity grouping, the scoring denominator, comparator and failure threshold before running the code. Keep negative arms. Tell me which information each method sees. Show a hand calculation, a deliberately invalid case, a numerical reconstruction and the smallest claim the result supports. Separate technical completion, external corroboration and permission to deploy.

A useful exercise is to run the synthetic demo, change one °C to K without conversion in a copy, and explain why the software refuses the window. Next compare B and C, then inspect the direct and reciprocal curve estimates. Never alter the archived fixtures to make a test pass.
