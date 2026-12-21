# What to run locally

| Task | Evidence and cost | Choice |
|---|---|---|
| Measured interpolation | Direct .01760 versus reciprocal .01773 log g/L in one new case. Both deterministic. | Direct by default, reciprocal as sensitivity. Never infer manufacturing yield. |
| Blind | Forest .725, simple .753. One simple seed takes about 24 ms for 48,466 preprocessed rows, 13 kB. | No qualified model. A smaller model that misses accuracy cannot be the default. |
| One anchor | Locked GP .411. Contrast .399. Ranking prior hits .656. Concentration widths near four logs. | Historical comparisons only. |
| Thermal support | Joint .472 on 86 groups. Single-seed inference about 13 ms for 17,641 preprocessed rows. | Ideal arithmetic in Workbench. Joint restricted. |
| Surfaces plus measured thermal | 1,317 rows. Joint .334, COSMO3 .342. Two parameter runs plus loading and reporting take 12.27 s total. | Restricted by stability, coverage and uncertainty. |
| Mixtures | Learned endpoint .226/.220. With two interiors the spline wins. | Visualize measured segments only. |
| Menu choice | Highest-first remains stronger than adaptive confirmations. | Display calculations, restrictions and gaps. No autonomous action. |

[Complete process measurements](../phase_4f/PERFORMANCE.csv). The 20k median grew 1.18%, below the 15% flag. No speed claim versus an external process with a different output. [GPU test](../../benchmarks/phase_4e/gpu.csv) shows roughly .16 ms resident versus 2.0–2.24 ms CPU at 1,048,576 elements, zero observed numerical difference, but 4.25–4.36 ms with copies plus setup. This kernel result does not measure neural training. Keep CPU. Folded fingerprint results do not justify losing exact neighbors. Per-seed measurements exclude feature construction. Concurrent high water marks are not per-model memory.

[Original 21-product inventory](../phase_4bcd/COMPETITOR_INVENTORY.csv) and [source URLs](../phase_4bcd/COMPETITOR_SOURCE_REGISTER.csv) remain the detailed task map. [Solvmate](https://github.com/Bayer-Group/solvmate) now describes a Rust CLI and an Apelblat checkpoint trained on BigSolDB 2.2. Reusing a model trained on the very challenge database would confound generalization. No other repository was checked out. Require a separately supplied release with an auditable held-out split. [COSMOquick](https://www.3ds.com/products/biovia/cosmo-rs/cosmoquick), [COSMOtherm](https://www.3ds.com/products/biovia/cosmo-rs/cosmotherm), [SCM](https://www.scm.com/amsterdam-modeling-suite/cosmo-rs/) and [DWSIM solid modeling](https://dwsim.org/help/main/61-how-the-solubility-is-calculated.html) require task-specific input and license review. No vendor marketing accuracy is entered into the matched table. No purchase, hosted inference or researcher contact.
