# Strict-mask sensitivity

Run `cargo run --release -p solventiq-cli --bin strict` after P2-B, P2-C and A08. P2-D applies the quality mask by ordinal, retaining the P2 pure-only partition. P2-E uses the separate graph-feature training cohort with the same test keys. Both are post hoc tests. Loads of the measured target are cross-checked to within 1e-9 log units. The 1,879 strict joint test rows form only 27 connected components and 28 solutes. These results are sensitive to the literature selection.

- Character ridge 0.74286 vs 0.91015 log MAE. Component-resampled interval for the paired difference [-0.368, +0.033]. Forest 0.74655, paired difference interval [-0.343, +0.007]. Both intervals include no improvement. Compare matched medians within each training pipeline.
- Among 202 exact-condition panels with at least three distinct candidates, character ridge located the most soluble solvent in 118 panels, forest in 94 and their respective medians in 89. Many panels share a solute. This measures maximum concentration, not recovery, solvent burden or safety.
- Of 1,000 matched DSC rows from 15 components, corrected ideal MAE 0.7162 is slightly higher than character ridge at 0.7127. The apparent advantage in the broader DSC subset is fragile. Anchored errors for 1,237 rows fall to 0.6337 from 0.6809 with three impossible shifted outputs. No commercial gate is cleared.
