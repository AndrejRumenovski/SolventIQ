# Can the model prioritize scarce measurements?
P4 is an exploratory conditional replay. All 411 panels use the same measured middle and hot values as in the P1c ranking. Mark a failure when the absolute error in nonnegative equilibrium recovery exceeds five percentage points. Treat a selected measurement as perfectly observed. Resolve at most floor(n/5) entries per panel, with a minimum of one, totaling 618. “None” retains all estimates. Replay with `cargo run --release --locked -p solventiq-cli --bin remeasure`.

| Selection | Fraction of 492 failures found | Mean panel absolute error | First choice | Mean missed potential |
|---|---:|---:|---:|---:|
| None | 0% | .02512 | 78.10% | .00490 |
| Uniform, 256 orderings | 17.10% | .02051 | 77.39% | .00489 |
| Highest estimated recovery | 13.82% | .02115 | 75.43% | .00521 |
| Lowest estimated recovery | 21.14% | .01986 | 78.35% | .00496 |
| Widest propagated interval | 21.95% | .01974 | 77.86% | .00507 |

The widest-interval policy locates 108 failures compared with 104 for the simplest low-recovery check. The P1 band has the same log width for every candidate. The ranking here comes entirely from the nonlinear material balance and clipping at zero. Remeasurement improves point estimates by construction while leaving the winner vulnerable to noise in unchecked alternatives. Regret did not improve under the proposed rule. This is weak evidence for quality control and no evidence of avoided experiments or manufacturing savings. Shared trial orderings and repeated chemical series are dependent. The five-point tolerance is a stress assumption and should be replaced by a site-agreed value before any external test.
