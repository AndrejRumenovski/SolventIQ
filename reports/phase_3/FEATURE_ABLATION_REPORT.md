# Controlled representation study

SmartCore forest settings, seed and source masks are fixed. Row MAE and paired mean component change from A have different weights. Intervals are 2,000 component resamples. All broad arms have 712 training and 247 evaluation components. A3d and E share a narrower domain.

| Arm | Inputs | Nodes | Rows | MAE | Paired change 95% interval |
|---|---:|---:|---:|---:|---|
| A | 25 | 102977 | 24129 | .75054 | reference |
| B | 43 | 93252 | 24129 | .72602 | −.04985 to −.00418 |
| C | 32 | 98526 | 24129 | .75286 | −.02041 to .00982 |
| D | 281 | 65343 | 24129 | .79622 | −.00392 to .05986 |
| G | 50 | 93681 | 24129 | .72496 | −.05173 to −.00784 |
| A3d | 25 | 91763 | 19260 | .70991 | matched reference |
| E | 35 | 88416 | 19260 | .72495 | −.01934 to .02927 |

A is the existing descriptor vector, with a common enhanced tree budget. Each molecule contributes mass, heavy atoms, HBD, HBA, polar surface, Crippen logP, rotors and charge. Add eight absolute differences and 1000/T. B adds nine substring counts per role including lowercase c and C(=O). They are representation-dependent aromatic and functional proxies. They are not validated group assignments. C adds seven interaction terms including donor–acceptor products and Tanimoto. D adds 128 OR-folded bits per role. G combines B and C based on the previous enhanced model. A25, A50 and A give .83889, .81801, .75054 at 178, 356 and 712 components. The 69 novel-solvent rows are too sparse to choose a feature class. Constant split budgets dilute informative draws in D. No single-descriptor causal inference.

**StericX.** The pinned Phase 2 table and conformers.py use stereochemistry checks, explicit hydrogens, ETKDGv3, MMFF94s convergence, six trials, 3 kcal/mol window and 298.15 K weights. The reference computes sphere union, dispersion, centroid occupancy, radius and compactness with a grid check. We replayed descriptors from the frozen file. No new geometries or active-site reference. Do not interpret centroid volume as ligand burial. E provides no robust improvement.

**BitMako.** Recompiled the original isolated reference. On 1,952 structures and 3,808,352 directed nonself comparisons with exactly the same folded bits, no first-neighbor changes, max scalar discrepancy 2.95e−8, ~38 ms vs 35 ms for the matching exact scan. Reducing 2048 to 1024 bits changes 70 neighbors. Do not swap native fingerprint generators, equate similarity with identity or add a dependency. Reference support and nearest-residual lookup remain exact. The small corpus cannot establish large-library scaling.

**F blocked.** No compatible, cleared solvation standard-state features, Hansen measurements or independently verified temperature mapping. Do not use target-derived gamma or force a simulated replacement. Actual features, code and hashes are in forest.rs, forest.json, bitmako.csv and freeze.sha256.
