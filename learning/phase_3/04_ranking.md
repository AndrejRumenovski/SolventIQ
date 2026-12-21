# 4 • Why lower error can make a worse choice

Suppose true log concentrations are −1 and −2. Forecasts −2 and −3 are one unit off but correctly choose the first solvent. Forecasts −1.55 and −1.45 have an average error of .55 and choose the wrong one. Regret is the loss in true value, here one log unit or a factor of ten.

Rust groups candidates into temperature panels. Sorting a score and checking the first three or five tells us whether the actual winner survived a shortlist. With three candidates, top-three success is guaranteed. The new study reserves six. A pair model penalizes misordered pairs using logistic loss. A list model converts all scores into relative weights by exponentiating and normalizing them, then increases weight on the true winners.

On 1,520 panels the blind blend wins about 42% of the time. Pair and list scores win about 29% and 39%. Tests check ties and independently sort the resulting lists. These differences mix model family and loss. No chemical safety decision follows from high x.

**Prompt improvement.** Ask for an example where a model has lower error and higher regret. Require exclusion logic before ranking and compare against a strong regression baseline.
