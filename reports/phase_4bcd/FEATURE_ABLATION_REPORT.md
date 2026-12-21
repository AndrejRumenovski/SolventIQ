# Matched descriptor ablation

Development fold 2, training 3–4, 36 trees, max depth 15, leaf 5, ten candidate features, seed 192. [All trials](../../benchmarks/phase_4bcd/dev_trials.csv) and [group effects](../../benchmarks/phase_4bcd/dev.json).

| Features | Row MAE | Interpretation |
|---|---:|---|
| A paired descriptors and 1000/T | .76740 | 25 dimensions |
| B plus graph counts | .74951 | Fewer spelling artifacts than token counts are expected |
| C plus 128 folded bits per role | .75457 | Count collisions possible |
| D plus interactions | .75736 | Includes solute–solvent Tanimoto |
| F plus polar and flexibility ratios | .75702 | Physical proxies only |
| G combines B, D, F | .74610 | 68 coordinates |
| E0 geometry-eligible A | .74767 | Different subset |
| E0 plus five StericX features per role | .72628 | Compare with E0 only |

Equal m gives the same candidate count per split, a smaller fraction in large designs. These are incremental tests, not separate datasets. No held-out optimization on fold 0. A quarter, half and all training components produced .80128, .77775 and .76740 on A. The learning curve uses deterministic nested component prefixes and cannot separate ordering from size.
