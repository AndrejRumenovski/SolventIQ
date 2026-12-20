# Thermophysical data assessment | 2026-12-20

**Do not pool NIST and the Zenodo datasets as independent evidence.** Source comparisons in `overlap.json` show 757 of 1,842 BigSolDB source strings and 379 of 1,115 MixtureSolDB sources match a NIST article ID after trimming and lowercasing. Those matches cover 48,233 and 55,957 rows respectively. A shared publication signals dependence even when values differ. One missing citation field (10.1021/acs.jced.9b00362) uses the archive path, leaving 11,922 populated distinct citation DOIs and 11,923 unique IDs overall.

## What was verified

[The NIST archive](https://doi.org/10.18434/mds2-2422) described by [Riccardi et al.](https://doi.org/10.1002/jcc.26842) includes five cooperating journals through 2019. The archive and XSD matched publisher SHA-256 files. Rust streamed the archive, parsed every JSON article and independently counted XML elements for every member. All 11,923 pairs agree exactly on 122,481 PureOrMixtureData blocks, 2,690,357 NumValues rows and 2,784,119 PropertyValue responses. This checks structural counts only. ReactionData contributes a separate 1,246 blocks and 2,577 rows excluded here. A release run on Ryzen 5 5600G with rustc 1.97.0 took 19.66 s and 51,636 KiB peak RSS including hashing, both encodings and compressed indexing. This is one wall-clock observation during concurrent work.

Of 61,113 compound declarations, 61 lacked usable keys. There were 8,517 distinct reported standard InChIKeys. Sorting complete component key lists within blocks gives 44,632 composition-independent chemical groups and 72,452 publication/group combinations. Unresolved identities affected 44 blocks and 2,141 rows. Keep these out of identity-based joins. A key cannot prove form, purity, measurement independence or crystal structure. The 2,725,485 responses with an uncertainty object require separate checks of coverage factor, method, evaluator and units.

## Solubility follow-up

Classify PhaseID lists by liquid or solution count plus crystal or gas flags. A single liquid with crystal and no gas gives 207,225 candidate rows, including 132,083 mole-fraction responses. One liquid with gas only gives 402,258 candidate VLE rows and multiple liquids without gas or crystal give 111,927 LLE candidates. These are search filters. Phase presence alone cannot establish an equilibrium measurement.

For two distinct keyed components require two phase entries, an explicit Crystal with the same registry number as the component whose direct mole fraction lies in (0,1) in Liquid, and a Kelvin temperature definition. This yields 53,215 candidate responses over 5,732 directed systems in 914 papers. Removing every DOI in either Zenodo primary solubility list leaves **7,354 responses from 200 papers and 889 directed systems**. Audit the original method, temperature values, phase stability, composition, aliases, replicate or literature reuse, salts and solid form before considering these for external testing. Novelty by DOI alone cannot guarantee a new chemical system. Freeze both DOI and chemical holdouts before fitting.

## Which properties support predictions

The 97 family/property labels in `property_inventory.csv` retain original units. Counts by method in `measurement_methods.csv` include reported and calculated methods. Temperature and pressure context columns flag a variable or fixed constraint definition. Outcome variables such as melting temperature do not by themselves set those flags. The schema describes the local block index with native constraints, variable extrema, components, phase, methods, uncertainty metadata and original member identifiers. Use original data to recover each condition vector and sample.

|Property and coverage|Use and exclusion|
|---|---|
|2,756 normal melting temperatures (K), 3,293 molar transition or fusion enthalpies (kJ/mol), 164,989 molar isobaric heat capacities (J/mol/K)|Pair the same form and transition. Convert kJ to J. Use liquid minus crystal heat capacity at matched temperatures. Exclude other transitions and decomposition.|
|44,979 activity coefficients, 45,970 excess molar enthalpies (kJ/mol), VLE and LLE|Estimate activity models with matched standard states, phases, composition and temperature. Infinite dilution and saturation differ. Check phase stability and avoid duplicate derived activity targets.|
|177,241 vapor or sublimation pressures (kPa)|Select liquid references for vapor fugacity calculations. Exclude sublimation from liquid correlations.|
|838,293 mass densities (kg/m³), 261,339 viscosities (Pa s)|Use measured solution density for solution volume conversions. Viscosity guides transport feasibility. Neither determines recovery.|
|SolProp 1.2 solvation free energies and enthalpies (kcal/mol at 298 K)|The archive ReadMe describes neutral solutes, a 1 mol/L free-energy reference, and distinct experimental and COSMO-RS sources. Use compatible standard states and a separate solid term. FreeSolv and other sources overlap.|
|Fusion Cycle partition coefficients (logP), melting, fusion and activity tables|Partitioning between liquids constrains transfer free energy, leaving solid stability unresolved. Retain pH and species distinctions. All 21,284 experimental-labelled activity rows have x=0. Treat as dilution evidence only. The 1,162,300 COSMO-RS rows are calculated.|

[Al Ibrahim et al.](https://zenodo.org/records/16275416) bundle multiple overlapping releases. Their all_solubility file contains 185,280 rows, including 157,077 matching BigSolDB solute and solvent SMILES and exact parsed Kelvin temperatures across 95,583 distinct triples. This is a string and condition match, without checking target equivalence. Their fusion table has only 4,657 finite targets among 5,184 rows. See `fusion_cycle_inventory.csv`. [Järvik and Rafique](https://zenodo.org/records/20640835) provide seven XLSX sheets despite CSV language in the abstract. See `des_inventory.csv` for headers and structural counts. The mixtures use wide temperature series, mass-specific fusion data and composition-specific properties. They remain outside the pure-solvent benchmark.

## Reproduction and rights

Run from the root with the shared BigSolDB and MixtureSolDB copies available.

```sh
bash research/thermophysical/acquire.sh
sha256sum --check research/thermophysical/raw.sha256
cargo test --release -p solventiq-thermophysical
cargo run --release -p solventiq-thermophysical
cargo run --release -p solventiq-thermophysical --bin coverage
```

The downloader resumes partial files, verifies NIST pinned digests and checks Zenodo sizes and repository MD5 against the saved metadata. See `thermodynamic_dataset_catalog.csv` for alternatives. Both auxiliary Zenodo records carry CC BY 4.0 at record level. Preserve attribution, change history and underlying rights reviews. [NIST terms](https://www.nist.gov/open/license) distinguish SRD from other federal works. The [cooperation statement](https://www.nist.gov/mml/acmd/trc/thermoml/thermoml-archive) describes permission from journal publishers. Acknowledge NIST and retain notices. Seek qualified review of third-party material, commercial training and redistribution before product use. No proprietary datasets purchased or accessed.
