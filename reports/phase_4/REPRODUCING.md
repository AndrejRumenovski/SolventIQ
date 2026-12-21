# Reproduce from the repository root
Use Rust 1.97.0, GNU/Linux x86_64, compiler and system development libraries. A new machine needs one authorized crate fetch per locked manifest. Cached registry required for offline checks. No protected data, Python or spreadsheet is needed by Workbench. The batch executable only writes to an existing chosen directory. Set a private umask, never use real customer files here.

```bash
umask 077
export CARGO_TARGET_DIR="$(mktemp -d)"
for m in workbench/Cargo.toml experiments/phase_4/Cargo.toml; do
  cargo fetch --locked --manifest-path "$m"
done
bash scripts/phase_4/check.sh
cargo test --release --locked --manifest-path workbench/Cargo.toml
export B="$CARGO_TARGET_DIR/release/solventiq-workbench"
out="$(mktemp -d)"
"$B" demo "$out"
"$B" open "$(find "$out" -name '*.siq' -print -quit)"
bash scripts/phase_4/screens.sh "$out/screens"
bash scripts/phase_4/profile.sh
bash scripts/phase_4/package.sh "$out/local"
```

For the exact clean source rehearsal use git archive 6625d40 in a new directory, a fresh CARGO_TARGET_DIR and check.sh with cached dependencies. That commit freezes the numerical product. Use the current branch for final documents and packaging. Without CARGO_TARGET_DIR the Workbench binary is in workbench/target/release. check.sh performs formatting checks, strict Clippy, debug tests and release builds for the two isolated manifests. Only the final release application was packaged. For validation extract the archive in a fresh folder, run sha256sum -c SHA256SUMS inside SolventIQ-Workbench and point B at the extracted binary. Capture script needs Xvfb, xauth, mcookie, xdotool and ImageMagick import. A private 1350 by 875 X display is used, with a fresh library. Other font scales and desktop themes can require adjustments. It terminates only its own test processes. Our optional OS tools were locally extracted from Ubuntu packages without changing system configuration.

## Frozen research and verification
Follow [Phase 3 prerequisites](../phase_3/REPRODUCING.md). Retain the original ignored data including the archived checksummed menus, traces and OSV zip. Set CARGO_TARGET_DIR to the existing target/p3 for previous runs, then restore the Workbench value. A refreshed security archive may differ. Do not replace frozen inputs. No restricted data downloads required for synthetic use.

```bash
export OPENBLAS_NUM_THREADS=1
CARGO_TARGET_DIR="$PWD/target/p3" bash scripts/phase_3/check.sh
bash scripts/phase_3/validate.sh
CARGO_TARGET_DIR="$PWD/target/p3" bash scripts/phase_3/replay.sh
bash scripts/phase_3/auxiliary.sh
.venv/bin/python scripts/phase_3/verify.py | cmp - benchmarks/phase_3/reference.json
sha256sum --quiet -c benchmarks/phase_2/acquired.sha256 benchmarks/phase_2/archive.sha256 reports/verification/archive.sha256
bash scripts/phase_4/replay.sh
.venv/bin/python scripts/phase_4/worksheet.py "$out"
.venv/bin/python scripts/phase_4/report.py
bash scripts/phase_4/validate.sh
```

replay.sh uses jq, unzip and the OSV archive under data/raw/phase_4. The original public snapshot URL is in LICENSE_AND_DISTRIBUTION_REVIEW.md. It reproduces stress tables, commercial arithmetic and the Linux graph, then checks the preserved demo report and earlier panels using a second implementation. Python reference and reports used NumPy 2.5.5, pypdf 7.4.2, ReportLab 5.1.3 with Noto Sans Regular and Bold, XlsxWriter 3.3.7 and openpyxl 3.1.5. For the worksheet, set CALC to an absolute soffice launcher (26.2.7.3 here) with an isolated initialized profile and OOXML recalculation enabled. Allow a first startup if the office runtime requests profile initialization. Only synthetic records are accepted by this benchmark design. It calls target/p3/release/solventiq-review and B. Native and historical runner outputs are compared exactly where appropriate. PDF text, numeric fields and chart presence are checked separately. Times, paths, export dates, screenshots, office metadata and binary hashes can vary.

The tracked benchmark worksheet, reports and clean-build inventory document the observed host. Local binaries live in ignored target/phase_4. Rebuilding the package needs a new destination. Regeneration of reports or independent run output should use an isolated checkout to avoid replacing any historical artifacts.
