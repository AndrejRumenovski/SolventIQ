# What the external model comparison can support

[External code and checkpoint provenance](../../research/phase_2/competition.md) · [four-state replay](../../benchmarks/phase_4bcd/fastsolv.log) · [secondary measurements](../../benchmarks/phase_4bcd/external.json)

From 24,129 comparison records, the archived [FastSolv](https://www.nature.com/articles/s41467-025-62717-7) interface excludes 3,026 water or disconnected cases and 66 without an eligible liquid density. On 21,037 identical structures and temperatures it reverses the approximate historical concentration shift log10(ρ/MW), with ρ in kg/m³ and MW in g/mol. The target is log10 x. Keep raw mapped predictions, even the eight with x ≥1. No assay was used for transformation. Four [checkpoints](https://zenodo.org/records/13943074) were loaded with strict keys and cached Mordred descriptors. Original prediction and direct tensor reconstruction agreed. Prior processing, standard state, descriptor and density versions and actual training exposure constrain any comparison. No matched interval or timing claim.

| Stratum | Rows / groups | FastSolv MAE | Extended MAE | G19 MAE | Eligible triplets / groups | First hits, FastSolv / extended / G19 |
|---|---:|---:|---:|---:|---:|---:|
| Compatible | 21,037 / 217 | .4178 | .6978 | .7175 | 1,814 / 183 | 73.70 / 55.51 / 52.32% |
| Possible v1 | 10,926 / 106 | .2056 | .7086 | .7237 | 953 / 93 | 85.73 / 56.14 / 55.61% |
| Outside v1 screen | 10,111 / 115 | .6472 | .6861 | .7108 | 861 / 93 | 60.39 / 54.82 / 48.66% |
| Block absent in v2.0 | 2,819 / 27 | .6835 | .6053 | .6587 | 243 / 27 | 54.32 / 53.91 / 44.44% |

v1 flags any connectivity or DOI match. v2.0 is a separate sensitivity, not a further disjoint cohort. Groups can straddle exposure flags. Extended outside-v1 row MAE difference +.03893 [−.06463, +.12726] flips to −.03297 [−.11148,+.03871] under equal component weighting.

Secondary decision audit specified in 80df62d after knowing aggregate errors. All methods received the same three query identities and zero references. 553 of 2,367 historical triplets lack complete support. Keep strict first maximum and count tied true bests as correct. On the 861 outside-v1 panels the paired extended minus FastSolv hit difference was −5.57 points [−12.33, +.40]. G19 lost 11.73 points [−19.22, −4.14]. Regret .15249 and .21177 versus .12198 log units. The smaller new fit performed poorly on this decision even though it beat its own matched control on prediction error. Report the external lead and the unresolved exposure simultaneously. No protected or commercially decisive comparison. See the JSON for median absolute error, RMSE, worst group, top two, regret and paired intervals. Each threshold and bootstrap unit is fixed across methods.
