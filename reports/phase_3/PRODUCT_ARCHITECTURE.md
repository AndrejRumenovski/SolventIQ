# Local scientific review, version 0.3.0

A laboratory scientist brings one declared solute, batch, form, assay method and single-solvent campaign. The executable is a thin file adapter. The library `solventiq_review::analyze` accepts two UTF-8 strings and returns a serializable report. No model download, Python, network, telemetry, database, cross-customer fitting or accounts. The separate research crate consumes the historical data loader by source path and calls the conditioning API. It is not needed for the CLI.

```text
JSON contract + original CSV
       |
strict schema / graph / mass / unit checks --> row diagnostics
       |
permitted site + form + equilibrium evidence --> exclusions or unresolved
       |
known endpoint or nearest bracketing pair --> measure missing endpoint
       |
measured / interpolated only --> cooling balance --> optional joint bounds
       |
input order + hashes + embedded sources --> new private JSON
```

Reuse solventiq-chemistry for valence, formula-derived mass and alias screening, solventiq-crystallization for balances, solventiq-optimization for conservative envelopes. No learned customer-facing prediction. Reviewed IDs and evidence remain assertions by the scientist. No automated regulatory approvals. `condition::Panel` is an experimental covariance updater for verified same-condition data. Separate incoming predictions from observed residuals. Reject duplicate IDs, hidden queries as references and repeated measurements. Stage 3 weights and scores never enter the demo.

**Failure model.** Invalid global configuration, schema ambiguity, repeated source IDs or unknown candidate IDs abort the run. Isolated candidate errors quarantine the full curve. Numeric inputs are finite and normalized before balances. A conflict invalidates the candidate. No interpolation across declared forms or batches. Output is created exclusively, synced and never overwrites an existing path. An interrupted write can leave an incomplete file. Treat it as invalid, preserve for review and rerun to a fresh path. The embedded files and SHA-256 enable replay, not authorship authentication. No signed executable, OS sandbox or tamper-proof ledger is claimed. Host access controls and protected directories are required.

Use the CLI for a dry run and a review meeting. Defer GUI work until observing whether users actually need integrated plot annotation, exception resolution or electronic approvals. No automatic verification of pressure, chemistry, safety, kinetics, purity, pH or stability.
