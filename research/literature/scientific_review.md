# Primary literature and provenance | 20 December 2026

**Keep this material outside the fitted benchmarks.** The Rust extractor reconstructed 371 published observations from eight original tables in seven papers. All seven DOI strings were absent from the two primary solubility releases after trimming and lowercasing. The 57 article–solute–solvent labels include repeated composition and temperature series. There is no demonstrated count of independent laboratory batches. Reuse of chemicals, laboratories and previously published measurements still needs review.

## Search and rights

The [catalog](literature_catalog.csv) separates full articles, supplements and abstract-level method leads. Europe PMC returned nine records for an open CC BY title/abstract query combining mole fraction, solubility and either pure solvents or ethanol. The [search script](acquire.sh) preserves the exact query. Eight articles qualified for full inspection. The high-pressure supercritical-fluid paper fell outside this liquid screening scope. Europe PMC full text returned HTTP 500. Public [NCBI Open Access](https://pmc.ncbi.nlm.nih.gov/tools/cloud/) article objects supplied XML, PDF and available supplements. The search is selective and omits papers using different terminology, non-open records and unindexed journals.

For each extracted record, attribution is by DOI to the authors and title listed in the catalog, under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The original JATS permissions and JSON license were checked. [Original files](article_manifest.csv) record URL, size, local digest and treatment. The PDFs, XML files and supplemental objects remain local. Numeric changes consist of reading scientific notation, stripping SD parentheses only from normalized values, applying explicit scale factors and expressing pressure in kPa. Retain the recorded cell text and coordinate when using any value. Do not infer solid form from compound identity.

| Primary table | Observations | Interpretation |
|---|---:|---|
| [Shakeel et al.](https://doi.org/10.3390/molecules24183404), p. 4, T1 | 60 | PPD shake-flask HPLC, five temperatures. Excluded calculated ideal row. |
| [Aydi et al.](https://doi.org/10.3390/ph13110395), p. 3, T1 | 99 | Amygdalin, ethanol mole fraction on solute-free basis, multiply reported values by 0.001. Eighteen endpoints. All eleven values at 293.15 K require clarification because the methods give a higher lower limit. |
| [Ghazwani et al.](https://doi.org/10.3390/molecules26113091), p. 3, T1 and T2 | 75 | Six neat solvents plus nine interior PG/water compositions. PG fractions are mass-based. Endpoints already occur in the pure table. |
| [Ahad et al.](https://doi.org/10.3390/molecules27041437), p. 5, T1 | 50 | TMZ HPLC. Last temperature 323.2 K. Preserve the H20 typographical label and SD text. Verify degradation and analyte identity before admission. |
| [Haq et al.](https://doi.org/10.3390/molecules27134043), pp. 4–5, T1 | 60 | Febuxostat at 101.1 kPa. Ideal values excluded. |
| [Montenegro et al.](https://doi.org/10.1021/acsomega.5c10953), p. 4, T2 | 12 | Four polyphenols, three neat solvents at 298.2 K. Scale by 0.00001. The reported absolute uncertainty can exceed a small value. Do not use a generic relative error. |
| [Galvão et al.](https://doi.org/10.1021/acsomega.6c04286), p. 3, T4 | 15 | Salicylic acid at 95.2 kPa. Select experimental column only. Exclude literature comparison and fitted curves. |

Across these sources 15 PEG-400 entries have a distributed molecular mass. Preserve the published convention, never encode the solvent as a unique small molecule. The table values are reported experimental estimates, sometimes computed from analytical concentrations. They are distinct from raw instrument files and model predictions.

## Supplements and counterevidence

The [gemfibrozil supplement](https://doi.org/10.6084/m9.figshare.8123927.v1) has material data, fitted curves and computed Hansen parameters. No original numeric solubility grid was extracted. The ACS parent articles above have CC BY 4.0 permissions but the separate [polyphenol supplement](https://doi.org/10.1021/acsomega.5c10953.s001) and [salicylic supplement](https://doi.org/10.1021/acsomega.6c04286.s001) are marked CC BY-NC 4.0 on Figshare. Their MD5 values match the corresponding PMC supplemental PDFs. Both are excluded from extraction. Four more ACS supplement records in the catalog are metadata-only for the same reason.

The [2026 Hansen study](https://doi.org/10.3390/molecules31071117) explicitly reuses several resveratrol observations. Supplement S2 includes below-quantification flags and pure-solvent concentrations in g/L. S3 reports binary mole fractions. The methanol and ethanol endpoint values for the resveratrol alcohol pair disagree with the corresponding repeated endpoints in the ketone sweeps. Do not silently repair or merge. Clarify material-level rights and the endpoint discrepancy before reuse. Other MDPI supplements inspected include fit plots, spectra or materials data.

## Consequences for the engine

- At 298.15 K Aydi T1 gives x = 0.00506 at an initial ethanol mole fraction of 0.40, above both pure values 0.00325 and 0.00056. Endpoints cannot locate this maximum. It is one observed grid maximum, with no claim about a continuous optimum. Require recovery of interior enhancements in a blind sweep before proposing composition optimization.
- [SolProp](https://doi.org/10.1021/jacs.2c01768) motivates separating the solid-state contribution from solvent transfer. [Buzzi et al.](https://doi.org/10.1021/acs.jcim.6c03244) compare cycle-based and directly trained mixture methods. Their abstract identifies systematic curve offsets and difficult cosolvency. Estimate within-curve shape and absolute calibration separately. Their evaluation population differs from the local benchmark.
- [PC-SAFT work](https://www.sciencedirect.com/science/article/pii/S0378381210004565) signals temperature-transfer limits. [Cocrystal work](https://doi.org/10.3390/molecules21050593) concerns a distinct stoichiometry. Require form-specific fusion inputs and chemical-state treatment before applying a single-solid residual.
- [Solvent design research](https://orbit.dtu.dk/en/publications/a-computer-aided-molecular-design-framework-for-crystallization-s/) separates recovery from practical constraints. [Eccles et al.](https://doi.org/10.1021/acs.cgd.5c01655) address impurity retention and measured crystallizations. This is direct prior art for the proposed workflow. A pure solubility estimate alone cannot support purity or isolated-yield claims.
- [Combined cooling and antisolvent work](https://doi.org/10.1021/acs.oprd.9b00244) requires composition-dependent nucleation and growth. Pilot evidence should include material balances, form checks, impurity partition, observation time and actual recovery alongside equilibrium predictions.

## Verification

Run `bash research/literature/acquire.sh` for missing files and `bash research/literature/replay.sh` for the locked Rust parser, tests and digest checks. Live metadata can change. Compare any changed digest with its stored snapshot before updating. Three unit tests exercise scales, standard-deviation handling and rejection at x ≥ 1. Per-table counts, coordinates, source checks and physical bounds are enforced during extraction. This is a study-specific parser. New article layouts require explicit mapping and independent review.
