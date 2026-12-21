# Workbench 0.4.1 • local Linux rehearsal

Run only on a permitted local machine, with synthetic examples. The tested target is Ubuntu 26.04.1 x86-64, glibc, X11 or Wayland libraries and working desktop graphics. The GUI was automated on Xvfb with software graphics. Native Windows and macOS are untested.

From the project root with a populated Rust 1.97 cache:

```bash
umask 077
export CARGO_TARGET_DIR="$PWD/target/4bcd-clean"
cargo build --manifest-path workbench/Cargo.toml --locked --offline --release
export B="$CARGO_TARGET_DIR/release/solventiq-workbench"
export SOLVENTIQ_HOME="$(mktemp -d)"
"$B" demo "$SOLVENTIQ_HOME"
"$B"
```

An internal rehearsal is also under target/phase_4bcd/SolventIQ-Workbench. Verify SHA256SUMS in that directory and run ./solventiq-workbench. No Python, network connection, ML downloads or CUDA required. Never open a customer project or untrusted file here. JSON and snapshots contain the original records. No backup or encryption service is included. Preserve the previous executable and its original revisions for rollback. See USER_GUIDE.md and SCIENTIFIC_CALCULATIONS.md. External release not cleared.
