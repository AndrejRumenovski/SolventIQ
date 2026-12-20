# Research log

## 2026-12-20 | Initialization
Rust 1.97, 12 logical CPUs and about 295 GiB free at intake. Agents 01/02/04 launched in parallel. Lead retrieved release metadata directly from Zenodo and began downloading all listed files. The first source distinguishes mol per litre of solvent from mol per litre of solution. Only mole fractions enter P1 and P2.

## Acquisitions, validation and transfer
Zenodo publisher hashes matched all files. Verified ThermoML census in both encodings. Ingested both primary tables to 19 Parquet shards. A14 ran calibration and eight diagnostic splits. A05 identified an unresolved solvent placeholder covering several names. Original P1 retained, with cleaned and labelled analyses separate. P1b compares paired ranking differences at component level. P1c excludes ten placeholder series. Fresh SoluBench release replay conducted offline. Three data sources, the released generator, task files and LOCO prediction files, are evaluated separately when records differ.
