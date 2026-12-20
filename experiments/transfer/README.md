# Conditional temperature and ranking experiment
The primary question is whether two measured points support a third within a qualified solvent system. It is essential to distinguish this from predicting an entirely unseen compound. Frozen rules and amendment chronology are in benchmarks/frozen_protocols/transfer*.md and external.md. To reproduce, build with `cargo build --release --locked -p solventiq-cli` and run from the repository root.

```sh
for scope in raw identified labelled; do
  target/release/transfer "$scope"
  target/release/challenge "$scope"
done
target/release/external
target/release/estimate 280 300 0.01 320 0.02
```

## Calculation and input limits
Use T in kelvin and 0 < x < 1 as mole fraction. Through measured hot (h) and middle (m) points fit y=log10(x) linear in 1/T. The cold prediction is y_m + (y_h - y_m)(T_m - T_c)T_h/[T_c(T_m - T_h)]. This assumes constant apparent dissolution enthalpy and no change in phase or mechanism. Require distinct increasing positive temperatures, series span >=20 K and anchor gaps >=5 K in the screen. Reject nonfinite arithmetic, expose unphysical extrapolations in research results, abstain in the single query CLI. Test exact analytic lines within 1e-12 log units. The CLI only checks numeric criteria. Equilibrium, form identity and valid operating range require external evidence.

Solute per mole solvent is x/(1-x). Potential is one minus cold divided by hot on that basis. Its sign is preserved. This upper-bound proxy assumes a saturated initial solution, no solvent loss, no solvate, no co-precipitation or impurity, no kinetics or downstream loss. The constant control uses the middle value for cold. Both rules use the hot value to compute potential. A stronger result for log x need not change the best attainable decision.

## Results and exploratory amendments
The original P1 has 7,260 curves. The identified variant excludes 10 with a hyphen solvent placeholder. Its 3,951 test curves cover 350 components, with 0.05763 log10 MAE versus 0.32136 and equilibrium potential MAE of 0.02513 versus 0.21701. No extrapolated x left (0,1). Nine measured potentials are negative. The 90% simultaneous radius ±0.28269 log units covered 88.86% of components and 97.72% of series. Top-1 selection tied at 321/411, with six paired wins each. Cluster resampling over 334 components gives a descriptive 95% interval of -1.69 to +1.65 percentage points. Regret improvement is compatible with zero. Only 570 labelled test curves remain under additional label restriction, with 55 panels. This sensitivity comparison is underpowered and selected after observing P1.

P1b cross-paper comparisons treat each direction as a comparison, never an independent sample. Only three labelled components qualify. The 26 directed comparisons reach 0.1215 log MAE versus a 0.1047 difference between measured values themselves. Do not infer inter-laboratory robustness. The stress resampler uses a fixed 64-bit linear congruential stream seeded 20261220. Larger component sets dominate panel-weighted estimates.

## External challenge
P3 holds the two-point rule and band fixed. ThermoML, restricted to binary, direct crystalline-component liquid mole fraction and varying temperature with only one property in each block, yields 665 series across 151 articles outside both Zenodo DOI sets. MAE 0.07352 vs 0.31556, worst absolute error 1.223, 94.59% series coverage but 86.09% simultaneous article coverage. Further excluding all reference solute Standard InChIKeys leaves 344 series from 76 articles and 100 solutes at 0.06516 vs 0.28612. Identity mapping is an independent RDKit reference audit. P3 article coverage differs from P1's connected-component target. Do not claim a calibrated external guarantee. The calculation is an exploratory secondary analysis without verified solid form, independent laboratory or industrial applicability. No NIST measurements enter training or distribution. See external.json for aggregate results.

## Audit qualification
Independent replay against XML rather than the Rust JSON path found 133 of the 665 external series share a solute and solvent key with a primary pure system or one component of a binary system. Fifty-seven hot points have x at least 0.5. Only 55 series explicitly use the method label “Phase equilibration”. Interpret these results as transfer across publication identifiers, with a separate 344-series new-solute-key test. Method and chemical novelty remain limited. See research/audit/external_check.json. No ranking or safety claim follows from P3.
