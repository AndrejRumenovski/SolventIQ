# Measurement ingestion and audit trail

## Verified projections

The Rust reader produced these Arrow-backed Snappy Parquet projections from the primary files on this machine. Each row keeps a pointer to its original fields. The release-level SHA-256 and each chunk digest appear in the adjacent `*_ingestion.json` files.

| Release | Data rows | Pure endpoints within mixtures | Structural rejects | Exact repeated field vectors | Parquet files | Parquet bytes |
|---|---:|---:|---:|---:|---:|---:|
| [BigSolDB 2.2](https://zenodo.org/records/22648301) | 125,752 | n/a | 0 | 0 | 8 | 2,151,968 |
| [MixtureSolDB](https://zenodo.org/records/18660057) | 175,166 | 28,870 | 0 | 0 | 11 | 2,697,540 |

The MixtureSolDB download has 19 headers. Its record description lists a twentieth field, RecordID, absent from this CSV. Use the input digest and data ordinal below. All 146,296 interior rows remain candidates for further scientific filtering. Exact vector equality is a narrow storage check. Repeated sweeps, DOI overlap, same-system replicates, aliases and pure-endpoint reuse can survive this check. Consult the quality and identity audits before modeling.

## Reproduction

Run at the workspace root after acquisition. The first command verifies tests, every output manifest and one matched ThermoML projection. The others illustrate individual tools.

```bash
bash tests/ingestion/replay.sh
cargo run -p solventiq-data -- ingest data/raw/22648301/BigSolDBv2.2.csv data/processed/ingestion data/quarantine/ingestion
cargo run -p solventiq-data -- inspect data/raw/5970538/SolProp_v1.2.zip
tar --occurrence=1 -Oxzf data/raw/nist/ThermoML.v2020-09-30.tgz 10.1007/s10765-005-5566-6.xml | target/debug/solventiq-data article xml
```

The CSV reader emits 16,384-record chunks under `v1-16384-{input SHA-256}`. Each stem names its first logical data ordinal. A marker is written by atomic rename after both files exist. Every restart scans the source, rebuilds duplicate state and checks both output digests. Validated chunks skip transformations. Damaged or missing files trigger local reconstruction. A changed input gets a separate directory. Preserve raw files unchanged and use one writer per input and destination. Consumers must wait for a successful exit and validate the current manifest. Any parser or projection change affecting cached rows requires a version bump. Digests verify byte identity against trusted manifests and do not establish authorship.

In one single-process debug replay per dataset, GNU time measured BigSolDB in 5.33 seconds with peak RSS 27,640 KiB, then MixtureSolDB in 6.19 seconds with peak RSS 29,996 KiB. These are repeat verification timings on a shared machine. They exclude cold conversion and do not support cross-platform speed claims. Memory includes one digest per distinct field vector plus the current batch. For larger corpora use a disk-backed digest index before extrapolating this result.

## Parquet contract

| Field | Type and semantics |
|---|---|
| source_sha256, record | UTF-8 hex digest of raw bytes and unsigned 64-bit 1-based data record excluding the header. Use CSV parsing to navigate multiline records. |
| doi | Required raw Source. DOI alias resolution and independent publication grouping happen downstream. |
| solute_smiles, solvent_a_smiles, solvent_b_smiles | Raw UTF-8 structures. Preserve source ordering, punctuation, stereochemistry and salts. B absent for pure data. |
| solid_form_label | Nullable original solute form label. A blank does not imply stable or shared crystal form. |
| temperature_k | Positive finite float64 kelvin. |
| x_solute | Float64 measured mole fraction, strictly between zero and one for this screening task. Derived activities, logarithms and alternative concentration units supply no extra observations. |
| fraction_basis, fraction_a, fraction_b | Binary only. Mass or mole basis on the initial solute-free solvent mixture. Both supplied float64 values must be in [0,1] and sum to unity within 1e-8 absolute. No repair or basis conversion. Tolerance is a numerical gate, independent of experimental uncertainty. |
| pure_endpoint | Binary only. A Boolean checked against exact pairs (0,1) or (1,0). Interior values must both be strictly positive and below unity. |
| duplicate | Later repeat of an entire decoded field vector within one input, based on SHA-256 of length-prefixed bytes. Retained so grouping and exclusion can be audited. |

Missing or ambiguous required columns, known derived activity headers and empty inputs fail the file. Width, numerical, missing-identity, composition and endpoint failures go to a JSON lines quarantine with ordinal, source digest, byte offset and reason. Additional columns remain in raw sources. A supported header alone cannot prove a file is experimental. Use the recorded source digests. The Rust CSV parser is permissive with quotes, so compare totals to the source release before admission.

## Other data contracts

The schema crate defines molecular identity, publication, protocol, solid form, thermodynamic property, pure measurement and binary extension. The canonical protocol key is DOI. Solid-form candidates require DOI, literal solute SMILES and label. Verify uniqueness and missing labels before joining. Preserve method, phase-change status and origin of fusion data. Protocol and form types describe normalized targets, separate from the two primary CSV projections. The normalizer uses kelvin = degrees Celsius + 273.15, Pa = 1,000 times kPa and J/mol = 1,000 times kJ/mol. Reject nonfinite or invalid values. Neither mol/L of solvent nor mol/L of solution nor g/100 g is accepted as mole fraction. Mass-to-mole conversion requires resolved molecular masses and denominator definitions.

The [NIST ThermoML archive](https://doi.org/10.18434/mds2-2422) reader projects an article into citation, compound InChIKeys, pure or mixture blocks and ordered row vectors of variable and property numbers with float64 values. For [Pátek et al.](https://doi.org/10.1007/s10765-005-5566-6), JSON and XML yielded byte-identical projections, 2 blocks and 257 rows. This is a single-article regression check. A property number is meaningful only alongside its parent block, definitions, units, phase, constraints and uncertainties. These stay in the raw article. The parser has no XSD-validation claim. It buffers one article, and the archive inspector streams regular file content from ZIP or gzip-compressed TAR without extraction. Use only trusted source archives. Neither projection creates additional data beyond the single source article.
