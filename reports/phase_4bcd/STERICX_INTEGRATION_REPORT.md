# StericX • local probe only

The [pinned source](https://github.com/AndrejRumenovski/StericX/tree/e957aaa5986f184a932adf99d7834ceb5277bce8) ran from its existing extracted snapshot. The [probe](../../benchmarks/phase_4bcd/probes.log) matched all 1,484 descriptor rows byte for byte. Six Rayon workers, 1.64 s, 11,984 KiB process RSS on cached conformers, with concurrent build load. This excludes conformer preparation.

Original reference preparation used ETKDGv3, explicit H, seed 7391, up to six trials, MMFF94s convergence, 3 kcal/mol window and Boltzmann weights at 298.15 K. Sphere-union volume, dispersion, central occupancy, radius and compactness enter E. 48 vs 96 slices is a numerical diagnostic. Flexible, uncertain-stereo and fragment coverage is limited. Centroid occupancy has no selected reaction axis or coordination center, so neither Sterimol nor percent buried volume has been assigned.

E versus E0 reduced row MAE by .02139 on 18,285 development observations, 178 groups. Equal-group difference −.02416, 95% interval [−.05769, +.00976]. No clear group gain or cross-family justification. Preserve offline ablation only. No geometry dependency in the release.
