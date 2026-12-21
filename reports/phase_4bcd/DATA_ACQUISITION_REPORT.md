# New source audit • 21 December 2026

This is a targeted local acquisition. [File URLs](../../research/phase_4bcd/urls.tsv) join by filename to [SHA-256](../../benchmarks/phase_4bcd/acquired.sha256). 22 files include landing pages and metadata. The date is the local run date. The original directory remains ignored. The Rust reader writes private derived tables separately. No data or weights ship with the app.

| Source | Contents and action |
|---|---|
| [Jackson et al. 2023, Leeds 10.5518/1299](https://archive.researchdata.leeds.ac.uk/1075/) | Downloaded XLSX, description and terms. Polythermal crystallization and dissolution for C16–C23 in dodecane and toluene. [Study](https://doi.org/10.1016/j.fluid.2022.113705) and [data paper](https://doi.org/10.1016/j.dib.2023.109198) count as one source. Evaluate only single solutes. |
| [Brykczynski et al. 2025](https://zenodo.org/records/15255508) | Three wax ester workbooks. Distinguish literature values, re-expressions, fitting and predictions. Carbon numbers alone cannot certify crystal state. No fusion imputation. |
| [Nevolianis et al. 2025, v2a](https://zenodo.org/records/15604045) | Original data.zip and README. Thermodynamic cycles combine pKa, neutral transfer, computed gas acidity and ionic terms. Ignore notebook backups, derived partitions and overlapping benchmarks. Model archives excluded from the neutral-solute study. |
| [Rafique et al. 2026, v2](https://zenodo.org/records/20609958) | Seven property tables for deep eutectic systems. Skipped alternate comma versions. Keep salt mixtures and gas uptake outside the neutral SLE model. |
| [Vonoprazan fumarate](https://doi.org/10.1021/acsomega.5c12959) and [paracetamol](https://doi.org/10.1002/cphc.70593) | Downloaded article XML. Salt, noncommercial/no-derivatives terms for the former and molecular simulation or prior-source exposure for the latter. Quarantine both. |
| [Mendeley, Delgado et al.](https://data.mendeley.com/datasets/g686s23sy5/1) | Landing and file metadata only. Numerical CSV request returned 403. No retry via alternate paths. |

Rechecked [Figshare](https://figshare.com/articles/8123927), [NIST](https://trc.nist.gov/RSS/), [BigSolDB](https://zenodo.org/records/22648301) and [MixtureSolDB](https://zenodo.org/records/18660057). The existing pinned inputs already cover these reference routes. Gas-in-brine AquaSolDB addresses another task. A [sodium salt study](https://www.mdpi.com/2673-8015/6/3/25) would require ionic and phase controls. No new transferable activity coefficients, matched enthalpy of solvation, ternary SLE or independent customer population qualified. This survey makes no claim to exhaustive global coverage.

Primary historical ledgers remain in DATASET_REGISTRY.csv, research/phase_2/acquisition.tsv, reports/phase_3/DATASET_INVENTORY.csv and data/manifests. Disk availability was about 253 GiB at intake and 244 GiB during clean builds.
