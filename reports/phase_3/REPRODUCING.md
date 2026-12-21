# Reproduction from the SolventIQ root

Local Linux run, Rust 1.97.0, Cargo, rustfmt, Clippy, Bash, Git, coreutils, jq, curl, Poppler, unzip, GNU time. Use the existing trusted offline dependency cache. The product does not require Python. Optional audits and PDF use the original .venv (Python 3.13, NumPy, RDKit, ReportLab and pypdf, see reference/requirements.txt). Noto Sans and DejaVu Sans required. Do not run older in-place training scripts in this working tree. Phase 1's lock guard refers to its original revision. Use the instructions at 317d221 for an isolated historical build.

## Product and clean build

```bash
bash scripts/phase_3/check.sh
work=$(mktemp -d)
git archive HEAD | tar -xC "$work"
(cd "$work" && bash scripts/phase_3/check.sh)
```

This checks formatting, all targets, strict Clippy, root and research tests, a locked release CLI, demo equivalence and historical summary digests. The initial two isolated builds used workspace-local tmp/phase_3 directories. Their logs there are host-specific. Read PRODUCT_WORKFLOW_GUIDE.md for the interactive demo.

## Full historical and scientific reproduction

Restore only authorized copies of original input snapshots per reports/phase_2/verification.md. Keep the two verified private TAR files in data/archives, raw directory, .venv and isolated tmp/phase2/source present, target created. No fetching of prior restricted data. scripts/phase_3/baseline.sh uses git archive of 8a8ebc6, symlinks the staged inputs and compilation cache and writes all regenerated results under a fresh scratch path. Reuse the path printed by the script. This is separate from the clean build.

```bash
mkdir -p tmp/phase_3 target
bash scripts/phase_3/baseline.sh >tmp/phase_3/original-run.log 2>&1
grep -E 'recheck\.|Frozen results reproduced' tmp/phase_3/original-run.log
bash scripts/phase_3/acquire.sh
sha256sum -c benchmarks/phase_3/acquired.sha256
bash scripts/phase_3/replay.sh
bash scripts/phase_3/auxiliary.sh
bash scripts/phase_3/profile.sh
OPENBLAS_NUM_THREADS=1 .venv/bin/python scripts/phase_3/verify.py | cmp - benchmarks/phase_3/reference.json
.venv/bin/python scripts/phase_3/report.py
```

In the existing workspace these commands use staged data/processed/phase_2 and data/processed/phase_3. For a fresh checkout after baseline, set PHASE2_PROCESSED to the printed recheck directory followed by /data/processed/phase_2 or symlink that directory as data/processed/phase_2. The Phase 3 replay writes its own fresh tree and checks all 13 digests against results.sha256. For auxiliary, profiling and Python checks in a fresh checkout create data/processed and symlink the Phase 2 path and the printed Phase 3 replay directory followed by /data/processed/phase_3 there under the corresponding names only if absent. Never replace existing sources. Both paths must be absolute. Profile requires the built CLI in target/p3. Cargo metadata inventory uses root workspace and standalone graph with duplicates.

The pre-fit freeze pins the earlier root Cargo.lock. replay.sh compares it with git show of the predecessor. The sole later root addition is solventiq-review. Checksums for the Phase 3 code, lock, public result summaries and private trace paths are separate. Fitted weights, raw evidence and individual prediction traces are local only. The research runner is a batch tool that writes local files if invoked directly. Use the scratch wrapper. Recheck appended source files against their digests even when a download succeeds. profile.sh produces host-dependent timings and validates the panel checksums at each thread count.

## Command and outcome ledger

See benchmarks/phase_3/commands.csv. It covers reproducibility, compilation, checks, scientific runs, profiling, references and document checks including development failures. It is not a terminal transcript of file inspection or editing. Baseline and reconstruction use the optional predecessor reference environment. Primary results use the historical data snapshot. A public checkout without those inputs can still run the product tests and synthetic workflow.

Use `bash scripts/phase_3/demo.sh` for a one-command synthetic demo and `bash scripts/phase_3/validate.sh` for full package checks with both processed trees available. If the prediction traces exist only in the fresh replay directory, use the absolute symlinks described above. The validation script reads the private traces and does not publish or fetch anything.
