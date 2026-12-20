# Verification and recovery runbook

Run from the SolventIQ root on Linux, with Bash, tar, gzip, coreutils, jq, curl, flock, GNU time, Cargo, Rust 1.97.0, rustfmt and Clippy. Work is local. Do not run Phase 1 reports or training scripts in the live tree to reproduce the baseline. The historical scripts can regenerate files in place.

## Executed evidence

| Check | Result |
|---|---|
| Historical snapshot | 317d221, clean before changes. All 73 payloads, 48 workspace and three standalone tests passed. Scientific, commercial and protocol hashes reproduced in a Git archive scratch tree. |
| Full check after changes | rustfmt, strict Clippy and locked tests passed in root, campaign and FeOs. 51 root tests, 11 campaign tests, 3 standalone literature tests. 65 passed, zero failed or ignored. FeOs is an executable comparison with no extra counted tests. |
| Assignment | RDKit 2026.09.3 Standard InChIKeys, Python graph traversal and SHA-256 assignment reconstruct 300,918 row links, 1,699 blocks and 1,295 components. DOI and alias leakage across folds was not found. |
| Numerical | Independent full Gaussian solves agree within 2.665 × 10⁻¹⁵ on 30,516 predictions. Separate reference recounted mixture events, unambiguous endpoint links, NIST article coverage, cooling balances and choices. At 20% spend, all 237 decision-loss replays matched. Arithmetic comparisons generally require absolute error below 1e−10, posterior comparisons below 1e−8. |
| Rebuild | A fresh scratch tree regenerated the development and final results, checked tables and partitions, re-read the compressed NIST source, reran FeOs and the independent verification, and matched all 44 frozen result digests. Input geometries in this run came from the archived StericX features. |
| Competitive | A distinct environment executed all four FastSolv weights. Original forward pass and independent layer calculation agreed exactly. Overlap and paired bootstrap were a secondary reference audit. Runtime files and external results have separate hashes. |

The same investigator wrote the two implementations. The calculation checks share certain inputs, including Rust feature vectors and frozen predictions. They do not establish independent scientific replication, a certified chemical identity system or experimentally valid manufacturing results. The printed timings describe one host under ordinary shared load. The assignment has been read and must now be treated as historical.

## Local verification

```bash
bash scripts/phase_2/check.sh
sha256sum -c reports/phase_2/package.sha256
sha256sum -c benchmarks/phase_2/external.sha256
bash scripts/phase_2/replay.sh
```

The replay script builds the separate Rust workspace, writes to a new tmp/phase2/recheck.* directory and exits on any digest mismatch. It needs the source snapshots unpacked in tmp/phase2/source, the local acquisition and the reference environment below. It leaves evidence in place. Set REBUILD_NIST=0 only to reuse an existing local external.csv. Set REBUILD_GEOMETRY=1 to recompute the independent RDKit conformers and compiled StericX probe as well. The latter requires the prior volume build and can be CPU-intensive.

## Reconstructing a clean checkout

Use the original [Phase 1 input instructions](../../README.md) or authorized local archive, then verify with bash scripts/verify_inputs.sh. The optional reference environment uses Python 3.13.14 and the locked requirements. Shell commands below target a new research environment with lawful access. The production paths do not require Python.

```bash
uv venv --python 3.13 .venv
uv pip sync reference/requirements.txt
bash scripts/phase_2/acquire.sh
bash scripts/phase_2/journals.sh
bash scripts/phase_2/sources.sh
sha256sum --quiet -c benchmarks/phase_2/acquired.sha256
bash scripts/phase_2/baseline.sh
bash scripts/phase_2/replay.sh
```

Live metadata responses can change. The separate internal Phase 2 TAR contains the 65 original paths. For recovery in a fresh workspace verify benchmarks/phase_2/archive.sha256 and extract the verified TAR there, then run sources.sh to unpack the pinned comparison code. Do not overwrite a changed snapshot or regenerate hashes to hide discrepancies. The old and new TAR files, raw payloads, model weights, row-level prediction logs and geometries are excluded from Git. The Rust archive loader and split files link all results to original ordinals.

For optional geometry reproduction use .venv/bin/python research/phase_2/conformers.py followed by bash scripts/phase_2/volume.sh in a scratch checkout. The checked-in steric.csv is the default reference. The source archive is isolated from existing founder repositories. Run the comparator only after staging the replay’s data/processed/phase_2 tree in that same scratch checkout. It uses the official CPU Torch wheel index, the pinned comparator.lock and local source and weight archives. FastSolv was not used by any Rust fit.

```bash
bash scripts/phase_2/comparator.sh
bash scripts/phase_2/package.sh
```

The document script requires Noto Sans, Noto Serif, DejaVu Sans, ReportLab 5.1.3, pypdf 7.4.2, the Phase 1 PDF and the checked-in result files. Review the rendered PDF pages with pdftoppm and verify that equations preserve minus signs. The summary CSV is a projection of the JSON files. Use the separate learning and workload CSVs for conditional policies.

## Optional performance probes

The campaign runner uses CARGO_TARGET_DIR=target/campaign and RAYON_NUM_THREADS=6. In a scratch workspace the release binaries performance and fingerprints measure balance, thermal, quantile and descriptor costs. Run bash scripts/phase_2/bitmako.sh for exact similarity and rustc --edition 2021 -C target-cpu=native -O research/phase_2/gpu.rs -o tmp/phase2/gpu for the Linux CUDA driver probe. Execute the latter only on compatible hardware with the menu traces. These are optional research probes. Never compare clocks as if they were scientific result hashes.
