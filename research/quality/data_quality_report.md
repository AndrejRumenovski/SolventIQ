# Experimental compatibility audit | 20 December 2026

## Decision

Use mole-fraction solubility in separate pure and binary evaluations. Reserve the stricter masks for sensitivity analysis. The supplied identifiers support grouping and conflict discovery. Experimental batch IDs and independently authenticated crystal structures are unavailable. Group counts are proxies, not estimates of statistically independent experiments.

| Raw scope | Rows | Solute strings | Solvent strings | Systems | Papers | Paper × system |
|---|---:|---:|---:|---:|---:|---:|
| [BigSolDB 2.2](https://zenodo.org/records/22648301) | 125,752 | 1,627 | 217 | 13,447 | 1,842 | 14,553 |
| [MixtureSolDB](https://zenodo.org/records/18660057) including endpoints | 175,166 | 810 | 135 | 2,984 | 1,115 | 3,044 |
| Mixture interiors | 146,296 | 807 | 135 | 2,980 | 1,115 | 3,038 |
| Endpoints reindexed by present solvent | 28,870 | 692 | 119 | 2,488 | 964 | 3,241 |
| Conservative pure mask | 6,671 | 105 | 85 | 884 | 128 | 895 |
| Binary diagnostic mask | 125,745 | 653 | 132 | 2,608 | 935 | 2,656 |

The [MixtureSolDB paper](https://www.nature.com/articles/s41597-026-07047-z) reports 3,001 systems and 750 pairs. Both reproduce using solvent names. Sorting SMILES and moving their fractions in tandem produces 2,984 systems and 744 pairs. Order alone changes neither count. Pure data contain 221 solvent names, binary 139. The literal hyphen represents multiple unresolved solvents in 319 pure and 1,450 mixture rows. Exact-string grouping can both collapse unknowns and split equivalent structures. See [identity validation](../identity/validation_summary.json). Eight pure CAS identifiers and two CIDs map to multiple solute strings, with one of each in mixtures. Never collapse on those identifiers alone.

## Overlap and conflicting values

- Normalize DOI by trimming and lowercasing. The two primary releases share 722 publications and 695 exact solute strings. In endpoint rows keep only the solvent with fraction one. Of 28,870 such rows, 24,259 have a pure match by solute, present solvent and exact kelvin, 21,415 also share DOI and 20,147 additionally share x. Excluding 85 matches on the placeholder leaves 20,062 candidate repeated rows. This counts rows, including repeated sweeps. No endpoint is admitted as a new independent binary observation.
- [Repeated keys](duplicate_analysis.csv) use parsed binary64 equality for T, x and both ordered solvent fractions. Compare only within the same composition basis. At fixed source, source form label and condition, 24 pure and 120 interior keys contain different x values. All such rows are indexed in [source conflicts](source_conflicts.csv). Across sweeps, 28,870 endpoints reduce to 21,251 DOI-condition groups, 211 with differing x. Mixture entries lack a solid-form field. A repeated key may represent a missing design variable, replicate, transcription error or genuine phase difference. Do not average it automatically.
- Ignoring source and form reveals 643 pure and 289 interior keys spanning more than 0.3 log10 units, roughly a factor of two. This descriptive screen includes unresolved identifiers and intentionally different phases. Maximum ranges are not measurement-error estimates. Entire-vector uniqueness found at ingestion does not detect these conflicts.
- The BigSolDB metadata describe v2.1 as an earlier release extended by v2.2. Never append it. [Thermophysical overlap](../thermophysical/overlap.json) shows 757 pure and 379 mixture publications shared with NIST. XML/JSON pairs describe the same work. Of 2,690,357 ThermoML pure/mixture rows, only 132,083 individual values even meet the broad solid/liquid mole-fraction candidate screen. The filtered binary SLE subset has 7,354 values outside both DOI lists. Verify phase, analyte, concentration basis and method before adding any.
- Fusion Cycle labels include 54,173 BigSolDB and 103,645 BigSolDB2 rows as well as SolProp subsets. Do not sum their releases. [SolProp](../datasets/solprop_inventory.csv) contains 3,329 standard and 92 high-temperature solubility rows with DOI overlap with BigSolDB. Keep QM and averaged records out of the independent label pool. Separate DES workbooks include gas uptake by mass and temperature-indexed transport properties, with mixed conventions such as Celsius and J/g. They are auxiliary sources pending component-level validation.

## Units and scientific eligibility

A04's zero structural rejects agree with positive finite temperatures and 0 < x < 1 for both primary releases. Pure T spans 243.15–425.77 K and binary 252.55–383.15 K. Every log10 x checks within 1e-6. Mixture fractions lie in [0,1], sum to one within 1e-8 and agree with endpoint flags. These tolerances detect representation errors and carry no experimental confidence interpretation.

Pure alternate concentrations use x/(1−x) × 1000ρ/M in mol per litre of pure solvent with ρ in g/cm³ and M in g/mol. For 1,522 pure rows x ≥ 0.5. Dilution approximations fail there. Solution molarity instead requires solution volume. Of the alternate concentrations or logs, 3,503 rows have missing fields. All paired numeric logs agree within 1e-6. In the 2,210-row density table 35 rows have whitespace around numeric fields and data ordinal 919 records isopropyl acetate density as “0,86618”. Quarantine that value until source review. The audit trims numeric whitespace and never silently replaces decimal commas.

Binary composition describes solvent before solute addition. Mass fraction w of solvent A would imply mole fraction (w/M_A)/(w/M_A + (1−w)/M_B) with verified molar masses. Grams solute per 100 g solvent, g, would imply solute mass fraction g/(100+g) in solution. Neither is a mole-fraction label. No conversion was applied. Raw endpoint, composition, alternate units and activity-coefficient columns remain available for traceability.

All pure rows resolve to one method by DOI and one solid record by DOI, solute SMILES and local label. There are 301 distinct nonempty article-solute-label groups and 110,939 rows with empty labels. Labels are local to a publication. 44,388 rows link to unchecked phase, 1,956 to reported changes and 20 are at or above the associated melting point. Another 34,413 lack that temperature. Pressure is missing on 26,127 rows. Replicate counts on 99,723 rows give no specimen IDs. The 59,680 gamma entries all map to pure measurements. Their reported ln gamma agrees with ln(x_ideal/x) within 1e-6. Of those, 13,639 link to unchecked phase. Absence of a reported transition must not be interpreted as verified stability.

## Replay, masks and leakage

After source acquisition and A05's Rust identity run, use the commands below from the workspace root. The reader streams hash checks then buffers both source tables for cross-indexing. A release run used 451,888 KiB peak RSS and 2.41 s on the shared host. Runtime varies. The release hashes in data/manifests protect ordinal stability.

```sh
cargo test -p solventiq-quality
cargo run --release -p solventiq-quality
sha256sum -c research/quality/results.sha256
```

[Quality checks](checks.json) include overlapping flags. [Quarantine](quarantine_manifest.csv) assigns the first failed rule once. Detailed ordinal exclusions live under data/quarantine/quality. The [admitted lists](admissible_benchmark_datasets/) contain one-based CSV data ordinals and fold IDs only. Join to source rows without changing their order. Exclusions restrict these diagnostics, with no deletion and no retroactive alteration to the frozen benchmark protocols.

1. Require valid T, x and log x. For pure rows require equilibrium, unique before/after XRD link with no change reported, T below Tm when known, and a nonempty source form label. Missing Tm still limits physical interpretation. For mixtures require valid interior compositions and basis. No binary result qualifies as a solid-form-controlled validation.
2. Reject placeholders, A05 Rust identity rejects and dot-disconnected species. Reject any repeated physical condition even if labels differ. This conservative veto prevents pseudo-replication while biasing coverage against extensively studied compounds. It is inappropriate for estimating population prevalence. No further rejection is made on model residuals. Binary masks contain 68,798 mass-basis and 56,947 mole-basis rows. Keep them separate.
3. Join exact solute strings and DOI vertices **across both entire releases** before exclusions. Hash each component's lexicographically least solute using SHA-256, take the first eight bytes as unsigned big endian modulo 5. Fold 0 tests, 1 calibrates and the remainder train. This prevents exact publication, solute and hence system overlap across the two selected sets. Alias leakage remains possible. Components spanning multiple sets count in each, so never sum component counts.
4. [P2](../../benchmarks/frozen_protocols/pure.md) uses only pure rows for its graph. The audit independently rebuilds that graph with the shared grouping routine and gets 25,435 test rows across the original pure partition. Adding mixture links moves 1,026 out of test and 927 in, yielding 25,336 before QA exclusions. The strict pure mask retains only 90 joint components and 1,975 test rows. See [counts](independent_sample_counts.csv).

## Supplementary data disposition

The [acquisition catalog](../datasets/acquisition/dataset_catalog.csv) and [thermophysical inventory](../thermophysical/thermodynamic_dataset_catalog.csv) retain exact release references. The audit covers primary records in depth and secondary datasets at screening level. It does not verify every transcription against source publications.

- AqSolDB has 9,982 rows, unique InChIKeys, 418 reported SD values above 0.5 log units and 103 exact solute strings shared with the pure release. Its TAB representation is redundant. SolCbio3 has 2,740 rows with 221 subsequent occurrences of an existing SMILES, 478 rows sharing a pure solute string and eight source fields with multiple “10.” tokens. Review the malformed first reference directly.
- FreeSolv has 642 distinct SMILES and 583 entries mentioning a default in the record. Do not treat default uncertainty as measured precision. Hydration free energy is a different target.
- Amlodipine summary contains 126 numeric means in mg/mL with volume-percent input. Six are flagged by the depositor as underestimated at high DMF/NMP content. The underlying measurements and summary means describe the same work. Neither fits a temperature-curve or mole-basis screen without further evidence.
