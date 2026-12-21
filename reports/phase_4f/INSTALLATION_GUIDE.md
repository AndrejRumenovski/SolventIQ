# Workbench 0.4.2 • local Linux rehearsal

Run only on a permitted local machine, with synthetic examples. The tested target is Ubuntu 26.04.1 x86-64, glibc, X11 or Wayland libraries and working desktop graphics. The GUI was automated on Xvfb with software graphics. Native Windows and macOS are untested.

From the project root with a populated Rust 1.97 cache:

```bash
umask 077
export CARGO_TARGET_DIR="$PWD/target/ef"
cargo build --manifest-path workbench/Cargo.toml --locked --offline --release
export B="$CARGO_TARGET_DIR/release/solventiq-workbench"
export SOLVENTIQ_HOME="$(mktemp -d)"
"$B" demo "$SOLVENTIQ_HOME"
"$B"
```

An internal rehearsal is also under target/phase_4ef/SolventIQ-Workbench. Verify SHA256SUMS in that directory and run ./solventiq-workbench. No Python, network connection, ML downloads or CUDA required. Never open a customer project or untrusted file here. JSON and snapshots contain the original records. No backup or encryption service is included. Preserve the previous executable and its original revisions for rollback. See USER_GUIDE.md and SCIENTIFIC_CALCULATIONS.md. External release not cleared.

## Archive

From target/phase_4ef run the following. Check the outer digest against the separate record in benchmarks/phase_4e/package.sha256 before extraction.

```bash
set -e
umask 077
sha256sum -c package.sha256
here=$(mktemp -d)
tar -xzf SolventIQ-Workbench-linux-x86_64.tar.gz -C "$here"
cd "$here/SolventIQ-Workbench"
sha256sum --quiet -c SHA256SUMS
export SOLVENTIQ_HOME=$(mktemp -d)
echo "$SOLVENTIQ_HOME"
./solventiq-workbench demo "$SOLVENTIQ_HOME"
./solventiq-workbench
```

Keep SOLVENTIQ_HOME outside the program directory. Record its path privately and use the same value at restart. For backup use Reports, then test opening the backup from a fresh session. To uninstall close the application and remove only the extracted program directory. Keep your project library and checksums. Open old revisions in their original version. The local checksum does not authenticate a downloaded executable.
