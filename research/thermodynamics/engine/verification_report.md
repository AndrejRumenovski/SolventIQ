# Rust thermodynamics | 20 December 2026

**Keep the physical calculation as a reference and admissibility check.** For a given solid and temperature the ideal calculation produces the same equilibrium mole fraction in every solvent. Solvent ranking needs independent liquid-phase information. An activity coefficient calculated from a target observation cannot serve as its own predictor.

## Physical scope

The library solves for a pure, single stable crystal in one homogeneous binary liquid at fixed pressure. Ignore pressure dependence, nonideal solids, solid transitions, hydrates, reaction, ionization, additional phases and kinetic barriers. Use the selected form’s fusion enthalpy H at melting point Tm and constant difference D = Cp(liquid) − Cp(crystal). Typed inputs are positive kelvin, positive J/mol and signed J/(mol K) respectively. [CODATA](https://physics.nist.gov/cgi-bin/cuu/Value?r=) gives R, implemented as 8.31446261815324 J/(mol K). Natural logs and f64 are used internally. The [independent implementation](https://chemicals.readthedocs.io/chemicals.solubility.html) executable and its worked example fix the sign convention. Its displayed equation lacks the overall minus sign in the code.

For u = (Tm − T)/T, integration of d ln(a)/dT = [H + D(T − Tm)]/(RT²) with a(Tm) = 1 gives

    ln(a) = [−H u/Tm + D (u − ln(1+u))]/R
    F = ln(x) + ln(gamma_1) − ln(a)
    ideal x = exp(ln(a))

For u below 1e−4, evaluate the bracket as u²/2 − u³/3 + u⁴/4 − u⁵/5 to reduce cancellation. The input guard requires 0 < T ≤ Tm and positive integrated-range fusion enthalpy at both endpoints. Even on that domain the constant D approximation needs measured heat capacities or a sensitivity analysis. D = 0 for the data comparison. Underflow to x = 0, singular inputs, nonfinite values and above-melting temperatures are rejected. The logarithm can be available when the mole fraction underflows.

The activity interface supports ideal, fixed gamma and [binary NRTL](https://doi.org/10.1002/aic.690140124). Set x₁ = x, x₂ = 1 − x, τᵢⱼ = bᵢⱼ/T with b in kelvin and symmetric dimensionless α ≥ 0. Use Gᵢⱼ = exp(−ατᵢⱼ). The component 1 formula is

    ln(gamma_1) = τ21 [x2 G21/(x1 + x2 G21)]² + τ12 G12 [x2/(x2 + x1 G12)]²

The reference state is pure liquid at the same T and pressure. Fixed gamma is only local. Signed b parameters require symmetry convention, origin, range and reuse clearance. The code implements no default chemical pair database.

## Verification and failure behavior

A positive composition bracket with upper bound at most one is mandatory. Use [roots 0.0.8 Brent](https://docs.rs/roots/0.0.8/roots/fn.find_root_brent.html) in log space with tolerance 1e−12 and explicit iteration budget. Refuse same-sign endpoints unless a boundary is already within tolerance. Propagate domain errors and reject any result outside the bracket or with |F| above 1e−10. The caller must isolate a continuous physical branch. Multiple solutions, a liquid miscibility gap, discontinuous inputs or ill-conditioned roots require additional stability analysis. Solver success alone cannot authorize an experiment.

Five Rust integration tests passed, including non-convergence, tiny and invalid inputs, melting limit, zero heat capacity correction, monotonicity in the stated ideal domain, NRTL Gibbs–Duhem derivative consistency and the [published ethanol-water test](https://thermo.readthedocs.io/thermo.nrtl.html). At 343.15 K and x₁ = 0.252 the reference γ values are 1.93605165145 and 1.15366304521. At 260 K, Tm = 278.68 K, H = 9952 J/mol, D = 0 and γ = 3.0176 the literature example gives x = 0.243400713 to displayed precision.

The 37-value independent grid in numerical_tests/ combines the worked example, 18 synthetic ideal examples and 18 synthetic NRTL root cases across 240–399.999 K with Tm = 400 K, H = 23 kJ/mol and D in {−25, 0, 50}. Comparison to chemicals, thermo and SciPy gave max |Δ ln x| = 1.404e−12 rounded up against a 1e−10 limit. The numerical tests combine example coefficients and hypothetical solids solely to exercise the solver. They establish no chemical applicability for those combinations.

## Experimental challenge

[BigSolDB v2.2](https://zenodo.org/records/22648301), [Krasnov et al.](https://doi.org/10.1038/s41597-025-05559-8), CC BY 4.0. Recalculated the derived gamma table from its T, Tm and H inputs. Among 59,680 rows, maximum absolute difference in ln ideal x and ln gamma was 3.324e−10. A gas constant sensitivity check gives 5.33e−15 in ln ideal x at R = 8.314462618, consistent with source rounding. R = 8.314 yields 0.00100344. The engine retains the full value. See reconciliation.json. None of these rows increase the independent experimental count.

For the actual experiment comparison we linked the original rows in A08’s conservative pure mask by normalized article, exact solute and form label. Require both DSC melting and DSC fusion heat. Convert kJ/mol to J/mol. All retained temperatures are below Tm. See thermodynamic_benchmarks.csv and numerical_tests/sle_measurements.csv for the ordinal, split and residual per observation.

| Scope | Rows | Papers | Systems | MAE | RMSE | Signed bias | Paper macro MAE |
|---|---:|---:|---:|---:|---:|---:|---:|
| DSC subset | 3,485 | 56 | 452 | 0.818 | 1.102 | +0.538 | 0.949 |
| Joint fold 0 | 1,073 | 18 | 139 | 0.897 | 1.159 | +0.549 | 1.056 |

All errors in log10(x), prediction minus measurement. Joint fold 0 is nested in the first result. It uses A08’s combined pure and mixture graph, distinct from the broader A10 calibration task. The full set spans only 52 raw solutes and the worst paper’s MAE was 3.377. No fitted parameters or inferential confidence claims. Article-level dependence, limited form evidence, D uncertainty and unmodeled liquid interactions prevent assignment of the entire error to any one mechanism.

## Dependencies and next gates

[FeOs](https://github.com/feos-org/feos) and [feos-core](https://docs.rs/feos-core/0.11.0) 0.11.0 were published 18 November 2026 per the crates.io snapshot in research/libraries. Active releases and a successful build provide a maintenance signal. Local inspection confirmed PC-SAFT, subset fugacities, symmetric activity coefficients and phase-equilibrium support. The core subtracts the log fugacity coefficient of each pure liquid from its mixture log coefficient. feos-derive supplies macros, feos-dft targets density functionals, quantity supplies unit types, num-dual supports derivatives. No complete crystalline-form parameterization for this use was established. The optional separately locked Rust probe duplicates a hypothetical PC-SAFT fluid under two labels at 275 K and 1 bar, no binary interaction. At five compositions, max |ln gamma| was 5.253e−12 against 1e−9. The symmetry check establishes executable compatibility. It provides no experimental PC-SAFT validation.

FeOs and its listed companion packages declare MIT OR Apache-2.0. Check the full optional graph, retained notices and independent parameter rights before distributing. The [roots crate](https://crates.io/crates/roots/0.0.8) carries BSD-2-Clause package metadata and LICENSE, while the Brent source header refers to MIT/Apache. Preserve notices and clarify with counsel before shipping. The alternative [root1d](https://docs.rs/root1d/0.4.1) declares GPL-2.0-or-later and was not incorporated. Argmin is a future candidate for parameter estimation, which needs independent calibration and test systems. Next, verify licensed pair parameters against independent activity and phase observations, measure form-specific heat capacities, add stability and phase boundary checks, then validate the coupled calculation on held-out systems.

## Reproduction

Run from the repository root with the A08 mask prepared and the pinned archive present. The Rust tests read the frozen reference CSV. Python is only needed to regenerate that comparison. The single release CLI run in timing.csv measured CSV parsing, calculations and writing with shared CPU load. No speedup claim.

    cargo test --locked -p solventiq-thermodynamics -- --nocapture
    cargo run --locked --release -p solventiq-thermodynamics
    CARGO_TARGET_DIR="$PWD/target/a07" cargo run --release --locked --manifest-path research/thermodynamics/engine/feos_probe/Cargo.toml
    uv run --no-project --with chemicals==1.5.2 --with thermo==0.6.1 --with scipy==1.18.1 python research/thermodynamics/engine/numerical_tests/reference.py
