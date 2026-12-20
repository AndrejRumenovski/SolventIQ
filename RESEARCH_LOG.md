# Research log

## 2026-12-20 | Initialization
Rust 1.97, 12 logical CPUs and about 295 GiB free at intake. Agents 01/02/04 launched in parallel. Lead retrieved release metadata directly from Zenodo and began downloading all listed files. The first source distinguishes mol per litre of solvent from mol per litre of solution. Only mole fractions enter P1 and P2.

## Acquisitions, validation and transfer
Zenodo publisher hashes matched all files. Verified ThermoML census in both encodings. Ingested both primary tables to 19 Parquet shards. A14 ran calibration and eight diagnostic splits. A05 identified an unresolved solvent placeholder covering several names. Original P1 retained, with cleaned and labelled analyses separate. P1b compares paired ranking differences at component level. P1c excludes ten placeholder series. Fresh SoluBench release replay conducted offline. Three data sources, the released generator, task files and LOCO prediction files, are evaluated separately when records differ.

## Independent and follow-up rounds
- A01, A02 and A04 acquired, verified and ingested the primary sources. A14, A08, A05 and A10 built frozen comparisons, eligibility and identity audits, and reconstructed the earlier models.
- A09, A11, A07, A12 and A13 ran graph learning, binary sweeps, physical controls, balances and ranking. A03 and A06 compared literature tables, methods, parameter needs and phase stability. A15, A16 and A17 tested competitive, buying and legal assumptions.
- Follow-ups added full SoluBench task generation, P1b clustered tests, P1c placeholder sensitivity, P2-D/E strict subsets, P3 source transfer, P4 remeasurement and O1c direct-temperature controls. Each addresses a concrete failure mode. No model is claimed to have passed confirmatory validation.
- A18 independently re-read ThermoML XML and reviewed the commercial arithmetic, identity overlaps and same-input worksheet. The lead reran the added controls in Rust and recorded them in reports/audit_response.md. The model ranking and raw-archive claims are qualified accordingly. No external publication or contact.
- Final integrated replay on 20 December 2026 completed through the post-audit comparisons and opportunity scoring. The local archive matched the pinned digest and embedded index. All 48 workspace and 3 standalone literature tests passed, with zero ignored. Formatting, strict workspace Clippy, result digests and 28-page PDF checks passed. Repeat with scripts/replay.sh, scripts/check.sh and scripts/verify_archive.sh. Runtime files are machine-specific.
- Report correction, 20 December 2026. A Rust recount of original MixtureSolDB rows selected by the frozen ordinal list confirmed 653 distinct solute strings among 125,745 rows. The earlier PDF transcribed 657 on page 4. The table now reads its counts from the audited CSV. The only text change is that cell. All scientific outputs and their digests are unchanged.
