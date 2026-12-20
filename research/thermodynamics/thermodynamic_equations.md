# Equilibrium equations and numerical contract

Scope is a molecular solute with one nonreacting solid form in a homogeneous liquid. T in K, p in Pa, n in mol, R = 8.31446261815324 J mol⁻¹ K⁻¹, molar energies in J/mol and heat capacities in J mol⁻¹ K⁻¹. Activities, fugacity coefficients, ratios and mole fractions are dimensionless. All logs are natural unless a subscript specifies 10. Predictions in log₁₀ x divide ln x by ln 10. Require finite inputs, and temperatures, pressures and reference fugacities strictly positive. Inputs and restrictions by model appear in [parameter requirements](parameter_requirements.csv).

## E1. Equilibrium and reference states

For a simple compressible mixture, G = H − TS, dG = −S dT + V dp + Σ μᵢ dnᵢ, μᵢ = (∂G/∂nᵢ) at fixed T, p and other mole numbers. At fixed T,p and overall inventories minimize total G over allowed phases, subject to nonnegative amounts and elemental or component balances. Equality of chemical potentials holds for an exchangeable component present in coexisting phases at an interior equilibrium. Absent phases require an inequality against their formation. Use the same physical species and standard state on both sides. See [IUPAC chemical potential](https://goldbook.iupac.org/terms/view/C01032).

For a pure-liquid Raoult reference at the same T,p,

    μᵢ = μᵢ* + RT ln(aᵢ)
    aᵢ = xᵢ γᵢ = fᵢ / fᵢ*
    g_mix/(RT) = Σ xᵢ ln xᵢ + gᴱ/(RT)
    ln γᵢ = ∂[n gᴱ/(RT)] / ∂nᵢ  at T,p,nⱼ≠ᵢ

The reference liquid can be hypothetical below melting. A Henry convention normalized at infinite dilution has a different reference. Do not substitute Henry coefficients, gas-to-solution free energies or aqueous molar concentrations without explicit standard-state conversion. For γ = 1 the liquid is ideal. Nonideality can either raise or depress saturation x. A different pure solute or solid transition changes the left boundary in E2.

From the [Gibbs–Duhem equation](https://goldbook.iupac.org/terms/view/15329/html), Σ xᵢ d ln γᵢ = 0 along compositions at constant T,p. In a binary liquid check x d ln γ₁/dx + (1−x) d ln γ₂/dx near zero inside a stable branch. Do not apply this fixed-T,p derivative to a varying-temperature saturation curve. For other constraints the thermodynamic differentials retain excess enthalpy and volume terms. At fixed composition, ∂(gᴱ/RT)/∂T at p = −hᴱ/(RT²), and ∂gᴱ/∂p at T = vᴱ. These relations make calorimetry and density useful independent tests. A single predicted saturation x gives no complete excess-Gibbs surface.

## E2. Crystal–liquid equilibrium

Let μ* be the pure liquid value and μˢ the stable pure crystal. Define ΔGfus = μ* − μˢ. At saturation, ln(xγ) = −ΔGfus/(RT). At pressure p and melting point Tm(p), ΔGfus = 0. Denote ΔHfus(Tm) by Hm and ΔCp = Cp,liquid − Cp,solid by D(T).

    Hfus(T) = Hm + ∫[Tm→T] D(s) ds
    Sfus(T) = Hm/Tm + ∫[Tm→T] D(s)/s ds
    ln a_sat = −[Hfus(T) − T Sfus(T)]/(RT)
    F(x) = ln x + ln γ(T,p,x) − ln a_sat

With constant D and u = (Tm−T)/T, the expression reduces to

    ln a_sat = −Hm(1/T − 1/Tm)/R + (D/R)[u − ln(1+u)]
    d ln a_sat/dT = [Hm + D(T−Tm)]/(RT²)

The ideal estimate x = exp(ln a_sat) is solvent-independent. Constant γ is only a local approximation. Setting D = 0 removes heat-capacity curvature by assumption. Positive D raises ln a_sat below melting relative to D = 0. Small u requires log1p or a series for u − ln(1+u). Integrate piecewise for real phase transitions with measured transition enthalpies and matching references. Do not extrapolate through melting, decomposition, reactions, hydrate or solvate formation. For a stoichiometric solvate, equilibrium instead compares the crystal potential per formula unit with Σ νᵢ μᵢ for all released species, incorporating solvent activity. For p different from the reference pressure at fixed T, add −∫(V* − Vˢ) dp/(RT) to ln a_sat at the reference pressure, and evaluate liquid activities at the actual p.

For a binary solvent blend, let z be the fraction of solvent A among solvent moles only. Liquid fractions at solute x are x, (1−x)z and (1−x)(1−z). For solvent-only mass fraction w, use z = (w/M_A)/[(w/M_A)+(1−w)/M_B] with positive molar masses in the same units. This assumes no solvent consumption or incorporation. A mass-based empirical model can retain w explicitly. Do not feed w directly as a liquid mole fraction to an activity model.

For a fixed solvent ratio the saturation derivative obeys

    d ln x/dT = [Hfus(T)/(RT²) − (∂ ln γ/∂T)ₓ] / [1 + x(∂ ln γ/∂x)ₜ]

Likewise δ ln x ≈ (δ ln a_sat − δ ln γ at fixed x)/(1 + x ∂ ln γ/∂x). A small denominator amplifies parameter error. A slope inferred from solubility alone does not identify fusion enthalpy. A root outside the physical domain must be flagged, not clipped. [Melting and curve extrapolation evidence](https://doi.org/10.1016/j.ejps.2008.10.009) and [the Rust verification](engine/verification_report.md) document scope.

## E3. Vapor and liquid stability

For a vapor of fraction y at total pressure p, fᵢᵛ = yᵢ φᵢᵛ p. With saturated vapor pressure pᵢˢᵃᵗ, the pure-liquid reference fugacity is pᵢˢᵃᵗ φᵢˢᵃᵗ exp[∫(pᵢˢᵃᵗ→p) Vᵢᴸ dp/(RT)] where the pure saturated state exists. VLE requires yᵢ φᵢᵛ p = xᵢ γᵢ fᵢ*. Ideal gas, negligible Poynting correction and φᵢˢᵃᵗ ≈ 1 reduce this to modified Raoult. For γᵢ = 1 it becomes Raoult. Otherwise solve for normalized phase fractions and phase amounts. A bubble point does not specify solid solubility. Check VLE endpoints against pure vapor pressure and use [NIST consistency tests](https://trc.nist.gov/TDE/Help/TDE103b_v4_0/VLE-DataSets-ConsistencyTests/QualityFactor.htm) appropriate to experimental paths.

LLE requires equal xᵢγᵢ between two liquids at T,p, Σ xᵢ = 1 per phase, and overall zᵢ = β xᵢᴬ + (1−β) xᵢᴮ. The trivial equal-composition solution is always possible. Test the dimensionless tangent-plane distance from reference z to trial liquid w,

    TPD(w|z) = Σ wᵢ [ln(wᵢ γᵢ(w)) − ln(zᵢ γᵢ(z))]

A negative value demonstrates instability. One nonnegative trial cannot prove stability. Search all candidate phases and multiple compositions, including boundary limits, and compare total Gibbs energies. If a phase split is feasible, solve the multiphase material balance and equilibrium together. The [Michelsen stability analysis](https://doi.org/10.1016/0378-3812(82)85001-2) motivates this gate. No such general flash is claimed in this workspace.

### Reproducible false root

[Standalone Rust example](stability.rs) uses a hypothetical equal-volume regular liquid with gᴱ/(RT) = χx(1−x), χ = 3 at the test temperature. This is also the α = 0 limit of E4 with τ₁₂ + τ₂₁ = 3. Take Hm = 25,000 J/mol, Tm = 325 K, D = 0. Solve analytically for T = [1/Tm − R ln(xγ)/Hm]⁻¹ at x₀ = 0.60. The resulting T is 323.920735 K.

The [computed residuals](stability.csv) change sign over (0.01,0.2), (0.5,0.7) and (0.8,1). Continuity guarantees at least three roots. At x₀ the residual magnitude is below 3 × 10⁻¹⁶, but the dimensionless curvature 1/[x₀(1−x₀)] − 2χ is −1.83333. A trial liquid at 0.05 gives TPD ≈ −0.210. The homogeneous solution is unstable. No conclusion about the stability of either other root follows from its sign bracket.

Run from repository root with the pinned Rust toolchain. The standalone check asserts residual below 10⁻¹², derivative agreement to 10⁻⁶ using a centered second difference of width parameter 10⁻⁴, zero self-TPD to 10⁻¹⁴, both negative trials and all three sign changes. The last CSV column is blank at pure x = 1 where the code avoids evaluating 0 ln 0. This is a constructed numerical test, with no measured chemical inputs.

```sh
mkdir -p target
rustc --edition=2021 research/thermodynamics/stability.rs -o target/a06-stability
target/a06-stability | cmp - research/thermodynamics/stability.csv
```

## E4. NRTL

For [Renon and Prausnitz](https://doi.org/10.1002/aic.690140124) local compositions, Gᵢⱼ = exp(−αᵢⱼ τᵢⱼ), τᵢᵢ = 0 and α is symmetric. The dimensionless excess energy is

    gᴱ/(RT) = Σᵢ xᵢ [Σⱼ xⱼ τⱼᵢ Gⱼᵢ / Σₖ xₖ Gₖᵢ]

Use E1 for both components. A07 uses τᵢⱼ = bᵢⱼ/T for directed b in K. For binary x₂ = 1−x₁,

    ln γ₁ = τ₂₁ [x₂G₂₁/(x₁+x₂G₂₁)]² + τ₁₂G₁₂ [x₂/(x₂+x₁G₁₂)]²

Exchange both component and parameter indices for γ₂. [NIST TDE](https://trc.nist.gov/TDE/TDE_Help/NRTL-AC-Model.htm) permits other temperature functions. Record the exact convention. Guard vanishing denominators and overflowing exponentials. Nonunique parameter fits or metastable roots require independent calibration and E3.

## E5. UNIQUAC and original UNIFAC

For [Abrams and Prausnitz](https://doi.org/10.1002/aic.690210115), use dimensionless volumes rᵢ and areas qᵢ, φᵢ = xᵢrᵢ/Σ xⱼrⱼ, θᵢ = xᵢqᵢ/Σ xⱼqⱼ, coordination z usually 10, and directed τⱼᵢ = exp[−(uⱼᵢ−uᵢᵢ)/(RT)] for molar interactions. Here φ denotes a volume fraction. Unlike E4, τᵢᵢ = 1.

    gᶜ/(RT) = Σ xᵢ ln(φᵢ/xᵢ) + (z/2) Σ qᵢ xᵢ ln(θᵢ/φᵢ)
    gᴿ/(RT) = −Σ qᵢ xᵢ ln(Σⱼ θⱼ τⱼᵢ)
    gᴱ = gᶜ + gᴿ

Use limiting ratios for absent species. Use separate residual surface factors only with a matching parameter set. Verify [implementation conventions](https://thermo.readthedocs.io/_modules/thermo/uniquac.html).

[Original UNIFAC](https://doi.org/10.1002/aic.690210607) uses subgroup counts νᵢₖ. Sum Rₖ and Qₖ weighted by counts for rᵢ and qᵢ. Retain the combinatorial term above. Define group area fractions Θₖ proportional to Qₖ Σᵢ xᵢ νᵢₖ and normalized to sum one. For Ψₘₖ = exp(−aₘₖ/T), a in kelvin,

    ln Γₖ = Qₖ [1 − ln(Σₘ Θₘ Ψₘₖ) − Σₘ Θₘ Ψₖₘ/(Σₙ Θₙ Ψₙₘ)]
    ln γᵢᴿ = Σₖ νᵢₖ [ln Γₖ(mixture) − ln Γₖ(pure i)]

Add the combinatorial contribution from E1. Require a consistent [variant](https://thermo.readthedocs.io/thermo.unifac.html) and complete directed interaction coverage. Missing pairs cannot silently receive a zero parameter. Dortmund variants change both temperature dependence and the combinatorial treatment.

## E6. Surface models

Represent a molecular COSMO surface by patches with screening charge density σ and area. For a single-profile COSMO-SAC form, let pₖ be the normalized area weights of the liquid, Eₖₗ the molar segment interaction energies, and Γₖ dimensionless segment activity coefficients. A representative self-consistency equation and molecular residual are

    ln Γₖ = −ln Σₗ pₗ Γₗ exp[−Eₖₗ/(RT)]
    ln γᵢᴿ = (Aᵢ/a_eff) Σₖ pᵢₖ [ln Γₖ(mixture) − ln Γₖ(pure i)]

Add the matching size/shape term. Use like units for molecular and segment area. Multi-profile versions separate hydrogen-bond classes and may add dispersion terms. Require profile normalization, grid and smoothing parity, log-sum-exp or equivalent stable evaluation, and convergence checks for both reference and mixture. Follow [Bell et al.](https://www.nist.gov/publications/benchmark-open-source-implementation-cosmo-sac) for validation.

COSMO-RS also solves segment equilibrium. In one normalized representation, μₖ = −RT ln Σₗ pₗ exp[(μₗ−Eₖₗ)/(RT)]. Integrate the σ potential over the molecular profile in segment units and include variant-specific combinatorial and energetic corrections. For the resulting liquid pseudochemical potential μ̃ excluding ideal concentration, ln γᵢ = [μ̃ᵢ(mixture)−μ̃ᵢ(pure liquid)]/(RT). See [SCM definitions](https://www.scm.com/doc/COSMO-RS/Calculation_of_properties.html) and [parameter families](https://www.scm.com/doc/COSMO-RS/COSMO-RS_and_COSMO-SAC_parameters.html). Fit files, conformer ensembles and hydrogen-bond parameters are implementation-specific. These equations define interfaces and tests, insufficient to reproduce a proprietary model.

## E7. PC-SAFT

For [Gross and Sadowski](https://doi.org/10.1021/ie0003887), use a dimensionless residual Helmholtz energy aʳ = Aʳ/(nRT). Its hard-chain and dispersion contributions may be extended by association and polar terms, depending on variant. Conventional dispersion combining rules use σᵢⱼ = (σᵢ+σⱼ)/2 and εᵢⱼ = (1−kᵢⱼ)√(εᵢεⱼ). With molar density ρ and compressibility Z,

    aʳ = a_hc + a_disp + a_assoc + a_polar
    Z = p/(ρRT) = 1 + ρ (∂aʳ/∂ρ) at T,x
    ln φᵢ = ∂(n aʳ)/∂nᵢ at T,V,nⱼ≠ᵢ − ln Z
    ln γᵢ = ln φᵢ(mixture liquid) − ln φᵢ(pure liquid at T,p)

Solve stable density roots and association fractions, then connect to E2. The pure hypothetical liquid may lack a usable root. Refuse invalid packing fraction or failed site balance. Consult [NIST’s nonassociating variant](https://trc.nist.gov/TDE/TDE_Help/eos-PC-SAFT.htm). Prefer a verified FeOS model over implementing the full Helmholtz series.

## E8. Hildebrand and Hansen

For a liquid away from criticality with nearly ideal vapor, Hildebrand δ = √[(ΔHvap−RT)/Vₘ] approximates the square root of cohesive energy density. In an equal-size binary regular solution, ln γ₁ ≈ V₁ φ₂²(δ₁−δ₂)²/(RT) with solvent volume fraction φ₂. Use volumes in cm³/mol and δ in MPa¹ᐟ² so that MPa cm³ = J. A crystal needs its hypothetical liquid value. Strong polarity, hydrogen bonding or major size differences violate this approximation.

For [Hansen distances](https://doi.org/10.1002/cphc.201700408), compare dispersion, polar and hydrogen-bond components in identical units. Rₐ² = 4(ΔδD)² + (ΔδP)² + (ΔδH)². RED = Rₐ/R₀ requires a positive fitted radius tied to a declared concentration and temperature criterion. Conventional mixture coordinates average by solvent volume fraction, a heuristic affected by volume contraction. RED below one is a classification inside the fitted sphere. It gives neither saturation x nor a stability criterion.

## E9. Empirical temperature and composition models

For fixed form and medium, a two-point apparent van’t Hoff line uses ln x = A + B/T, B in K. Under constant γ and negligible D, B = −Hm/R. Otherwise B describes the local fitted slope, subject to E2. A modified Apelblat fit uses ln x = A + B/T + C ln(T/T₀), T₀ a fixed positive reference in K. Changing T₀ shifts A. Effective slope enthalpy along the curve is R(CT−B). Three temperatures identify three coefficients only if full rank, leaving no residual degrees of freedom at equality. Use centered predictors and a rank-revealing factorization. Test curvature on independent temperatures. Reject nonfinite inputs, nonphysical x and extrapolation across a transition.

For one Jouyban–Acree form with solvent-only fractions f and g = 1−f on a declared basis, same-T pure solubilities x₁ and x₂ and natural logs,

    ln x_mix = f ln x₁ + g ln x₂ + (fg/T) Σₖ Jₖ (f−g)ᵏ

Here Jₖ are in K. If logs change to base 10, divide Jₖ by ln 10. The correction vanishes at endpoints. Swapping solvent identities requires swapping f,g and the endpoint labels, and negating odd coefficients, or using one canonical orientation. Endpoint measurements alone do not determine Jₖ. A finite polynomial cannot establish a physically stable phase. The [published resveratrol example](https://doi.org/10.3390/molecules26113091) and [local mixture adaptation](../../experiments/binary_mixtures/binary_mixture_report.md) have different fitting and validation protocols.
