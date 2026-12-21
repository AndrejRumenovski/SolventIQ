# Reproduce locally from the repository root

Use only the existing authorized local research cache. Commands assume Bash, GNU utilities, jq, unzip, Git, cargo/rustc 1.97, the Linux target and the recorded paths. [Host](../../benchmarks/phase_4bcd/host.txt) and the root, Workbench and campaign lockfiles specify the toolchain and versions. Python references require the existing .venv, NumPy, RDKit, pypdf and openpyxl. Report generation uses ReportLab and Noto Sans. The desktop runtime requires none of them. Original and derived data, fitted checkpoints and external environments stay local and untracked. Git alone cannot supply them.

## 1. Verify the baseline in isolation

```bash
set -euo pipefail
umask 077
root=$PWD
mkdir -p tmp target
base=$(mktemp -d "$root/tmp/historical.XXXXXXXX")
git archive bd682fe7b988defb4086678c854691ab0b0a7806 | tar xf - -C "$base"
ln -s "$root"/data/{raw,processed,archives} "$base/data/"
ln -s "$root/.venv" "$base/"
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$base/build"
(
 cd "$base"
 bash scripts/verify_inputs.sh
 sha256sum --quiet -c benchmarks/phase_{2/acquired,2/archive,3/acquired,4/artifacts}.sha256 reports/verification/archive.sha256
 bash scripts/phase_4/replay.sh
 cargo test --locked
 cargo test --locked --manifest-path workbench/Cargo.toml
 cargo build --locked --release --manifest-path workbench/Cargo.toml
)
export OLD="$base/build/release/solventiq-workbench"
```

[Replayed baseline](../../benchmarks/phase_4bcd/baseline.log). Product source matched 6625d40. Keep scripts inside their corresponding snapshot. The acquisition metadata is in research/phase_4bcd/urls.tsv. The optional acquire.sh fetches missing public payloads only. Preserve changed bytes separately and investigate any mismatch. No retry of restricted routes.

## 2. Rebuild and rerun the research

```bash
s=scripts/phase_4bcd
b=benchmarks/phase_4bcd
export CARGO_TARGET_DIR="$(mktemp -d "$root/target/clean.XXXXXXXX")"
bash "$s/check.sh"
export B="$CARGO_TARGET_DIR/release/solventiq-workbench"
bash "$s/replay.sh"
```

replay.sh reads committed HEAD. It requires the archived traces, verifies acquired, inputs, local and selection SHA-256 inventories and compares the original Workbench lock in freeze.sha256 at bd682fe. Only its package version subsequently changed. No historical output is overwritten. The script creates a private Git export and extracts only the anions CSV from the downloaded archive. The Rust driver recomputes assignments and the 19 dev trials. It checks choice 16 before scoring, then runs panels and decisions, checks raw traces and reaggregates results including historical timings. Do not use comparison outcomes to select models. The dash in old chemical strings produces an expected RDKit warning. Local traces and research checkpoints are under data/processed/phase_4bcd. Never install them in the desktop.

## 3. Compare releases and external controls

```bash
run=$(mktemp -d "$root/tmp/perf.XXXXXXXX")
bash "$s/pairs.sh" > "$run/paired.csv"
.venv/bin/python "$s/regression.py" "$b/paired.csv" "$run/paired.csv"
"$CARGO_TARGET_DIR/release/kernels" > "$run/kernels.csv"
bash "$s/hardware.sh" "$run/accelerator"
bash "$s/competitor.sh"
bash "$s/probes.sh"
bash "$s/package.sh" "$run/dist"
bash "$s/package_test.sh" "$run/dist"
```

Do timing runs alone on a comparable idle host. Pairs require both release binaries and temporary output space. hardware.sh requires the optional cached benchmark sources, NVIDIA driver and compatible device. competitor.sh uses the local locked FastSolv environment, source and descriptor cache in tmp/phase2. probes.sh expects the cached isolated StericX example in the same folder and FeOs parameters. See [earlier setup](../phase_2/README.md). No separate source checkout is required here. GUI automation needs the Xvfb, xdotool and X libraries staged under tmp/phase_4/x plus ImageMagick. For the original direct profile use scripts/phase_4/screens.sh with the same environment paths as desktop.sh. Double-check the output counts and the selected profile in saved JSON.

For the worksheet use a new, existing directory as the argument to scripts/phase_4/worksheet.py with the same B, CALC pointing to the isolated tmp/phase_4/lo executable and PYTHONPATH set to tmp/phase_4/py. It also requires the original release CLI in target/p3/release/solventiq-review. Do not compare unequal report workloads as speed trials.

## 4. Review and regenerate documents

In a separate export of HEAD, use the same .venv interpreter to run scripts/phase_4bcd/tables.py and scripts/phase_4bcd/report.py. The scripts read the preserved benchmark summaries. The latter writes output/pdf/SolventIQ-Phase-4BCD.pdf. Render with pdftoppm and check all pages. Logs contain local paths and variable timings. Rebuilt example files contain timestamps so the tarball digest can change. Check deterministic scientific fields, manifests, test counts and the >15% repeat alert, not a universal wall time.

The final archive test calls both GUI workflows and check_reports.py on their four new PDF/JSON pairs. Use [package-final.log](../../benchmarks/phase_4bcd/package-final.log) for the local hashes. The initial package was preserved privately after its stale interpolation label was detected. Only the corrected build in target/phase_4bcd is intended for rehearsal.

To check the tracked evidence set on the recorded revision, run `sha256sum --quiet -c benchmarks/phase_4bcd/artifacts.sha256` from the project root. The recorded checksums are for this local snapshot. Independent numerical reproduction still requires the private caches.

Run `.venv/bin/python scripts/phase_4bcd/audit.py` to validate dossier links, table widths, timing design, finite JSON values, QA counts, GUI evidence and selected PDF text including signs and thresholds.
