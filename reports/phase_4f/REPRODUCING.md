# Reproducing the local study

Use Bash from the project root. This is a private-cache reproduction. Rust 1.97, frozen Cargo locks, GNU tar, jq, sha256sum, unzip, GNU time and the authorized data/raw and data/processed caches are needed. The reference and document environments are separate from Workbench. Use a private, executable TMPDIR with adequate space and quota. Never replace preserved evidence with a rerun. The commands below place the generated outputs in a fresh export.

## Verify and rebuild

```bash
set -euo pipefail
umask 077
root=$PWD
for manifest in artifacts acquired private solprop solprop-trace notices; do
  sha256sum --quiet -c "benchmarks/phase_4e/$manifest.sha256"
done
mkdir -p tmp/ef
log=$(mktemp "$PWD/tmp/ef/clean.XXXXXX")
bash scripts/phase_4ef/clean.sh >"$log" 2>&1
d=$(head -1 "$log")
(cd "$d" && bash scripts/phase_4ef/replay.sh "$root")
```

clean.sh exports HEAD with a fresh target and links only to the earlier cached inputs, saved prediction panels and the local reference environment. It runs formatting, Clippy with warnings denied, debug and release builds and tests for all four manifests. replay.sh regenerates the Leeds, BNN and profile tables, builds legacy keys with RDKit, reruns the residual and development stages, checks the winner, then executes final, evaluate, mix, menu, cosmo, equilibrium and physical-check. It invokes the Rust verification, timing, set and ambient summaries, checks all 78 private digests and compares the tables. The ambient step reuses the separately hashed external trace. The digest check above presumes the local private files are present. A code-only checkout cannot substitute for them.

The baseline was run before source changes at e530b6c using scripts/phase_4ef/baseline.sh with this repository's history and authorized caches. For historical snapshots see [BCD instructions](../phase_4bcd/REPRODUCING.md). The earlier 4A mutable Workbench hashes belong to bd682fe. Do not run old manifest checks against today's application tree. Keep the earlier branch and release.

## Release and performance

```bash
export CARGO_NET_OFFLINE=true
export B="$d/build/release/solventiq-workbench"
export OLD="$root/target/phase_4bcd/SolventIQ-Workbench/solventiq-workbench"
pkg=$(mktemp -d)
bash scripts/phase_4ef/package.sh "$pkg"
bash scripts/phase_4bcd/package_test.sh "$pkg"
bash scripts/phase_4ef/gui.sh "$pkg/study"
bash scripts/phase_4bcd/pairs.sh >"$pkg/pairs.csv" 2>"$pkg/parity.log"
bash scripts/phase_4ef/worksheet.sh "$pkg"
```

GUI replay assumes the local Xvfb tools under tmp/phase_4/x, xauth, xdotool, Poppler, free private displays and software OpenGL. The Calc reference also needs the staged LibreOffice profile, legacy binary and Python worksheet packages. Preserve timing logs as new trials. To obtain timing summaries for a new run, put only the new pairs.csv in the temporary export under benchmarks/phase_4e and run build/release/performance from there. hardware.sh under scripts/phase_4bcd accepts a fresh output directory for the separate GPU and bit-vector probes. Use [installation instructions](INSTALLATION_GUIDE.md) to run the existing local package.

## External references and acquisition

* Existing originals are preferable. scripts/phase_4ef/acquire.sh retrieves missing public files listed in research/phase_4e/urls.tsv. The cycles metadata URL failed previously. The archive is already pinned under thermophysical. Never substitute different versions for missing files. scripts/phase_4ef/notices.sh retrieves only upstream license texts at exact source revisions. Metadata may change, so compare hashes before reuse.
* scripts/phase_4bcd/competitor.sh checks cached FastSolv inputs, strict checkpoint execution and the prior output files. scripts/phase_4bcd/probes.sh replays the local FeOs and StericX references. Both require the previous isolated tools and comparison caches.
* For SolProp use the same Python 3.13.14 CPU comparison environment plus isolated extras. From the root, use uv pip install --python tmp/phase2/competitor/bin/python --target tmp/ef/spdeps --no-deps -r research/phase_4e/solprop-extras.txt if absent. Run scripts/phase_4ef/solprop.sh with Bash in a private export linked to tmp/phase2/competitor and those extras. It extracts only the pinned public packages under tmp/ef, requires weights-only loading and produces data/processed/phase_4e/solprop.csv. Check solprop-trace.sha256, then run build/release/ambient --single and build/release/ambient. No downloaded Python code belongs in production.
* For the report use .venv/bin/python scripts/phase_4ef/report.py in the temporary export with ReportLab, Noto Sans and the committed captures. Render all pages with pdftoppm. To regenerate the gate sheet compile scripts/phase_4ef/table.rs with rustc --edition 2021 and send stdout to a fresh CSV. The human-reviewed inputs are research/phase_4e/comparison.csv. Positive improvement means movement toward the goal. The tables distinguish baseline differences from intervals against named controls.
