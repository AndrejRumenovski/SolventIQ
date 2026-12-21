# Review a measured campaign locally

Use synthetic records first. From the project root choose a fresh output directory. Keep real records outside source control and only in an authorized private workspace. All values, labels and approvals in this demo are fictional.

```bash
cargo build --locked --release -p solventiq-review
work=$(mktemp -d)
demo=experiments/phase_3/demo
target/release/solventiq-review "$demo/config.json" "$demo/measurements.csv" "$work/review.json" --table
cmp "$work/review.json" "$demo/expected.json"
```

With CARGO_TARGET_DIR set, use its release directory. Omit `--table` on a logged console. The table prints opaque IDs and outcomes. The JSON contains **all original measurements and structures**. Never export it as a sanitized summary. Exit zero means a report was created. Read every candidate even on success.

1. Start from [config.json](../../experiments/phase_3/demo/config.json). Use schema solventiq/review/1, precise single-species SMILES and matching g/mol. Specify one fixed form, batch, method, hot and cold K, relative loading in (0,1], recovery floor in (0,1] and positive maximum gross kg/kg product. The two objectives are side-by-side comparisons of recovery and solvent burden. There is no ranking switch.
2. Declare one stable candidate ID per solvent. `allowed` is an explicit user decision. Evidence includes a traceable record, review of identity, unchanged unsolvated solid, equilibrium, single liquid, safety, environmental, compatibility and site decisions plus window in K. Omit evidence if unknown. Do not copy example permissions. Optional bounds must jointly enclose both endpoint x values, cite their source, and include a scientist-selected maximum full width in log10 units. They are scenarios unless separately validated.
3. Import [measurements.csv](../../experiments/phase_3/demo/measurements.csv) in exact header order. Use unambiguous decimal points. Failures point to one-based CSV records after the header. Correct the source with an auditable revision, retaining the original. Never silently average discrepant observations.
4. Compare the table with [expected console](../../experiments/phase_3/demo/console.txt). In JSON, inspect `cold` and `hot` row indices, curve alternatives, joint bounds, reasons and next measurement. The demo gives 80.81% theoretical recovery and 2.802 kg/kg for A. B needs confirmation even though its interpolated point estimate is higher. C is extrapolated and cannot feed a balance. G has conflicting readings. No result implies isolated yield.
5. Decide whether to request a missing hot value first, then cold. This deterministic evidence request only fills a missing endpoint on a reviewed candidate. It does not select the next solvent, authorize experiments or guarantee the greatest information gain. Retain the JSON with configuration, engine revision, Cargo.lock and local reviewer record.

## Sample export contract

| Field | Required representation |
|---|---|
| source_id | unique nonblank source reading, retain link to notebook |
| solute, solvent_id, solvent | exactly matching configured solute SMILES, candidate ID, solvent SMILES |
| form, batch, method | exact same reviewed metadata throughout |
| temperature, temperature_unit | number then K or degC, converted to absolute K |
| value, unit | positive x strictly below one or g/kg_solvent using approved masses |
| qualifier | = only. Bounds and censored assays require adjudication |

Gram input converts q=(g per kg solvent) MW_solvent/(1000 MW_solute), x=q/(1+q). No support for unspecified percentage, molarity, volume mixture, pressure shifts, hydrates, salts, multiple fragments or charged species. Mass agreement within 0.5% is a screening tolerance. Canonical aliases and malformed structures block use, but tautomer, isotope and stereochemical edge cases still need manual checks. Temperature matches within 1e−8 K. Rows within 2e−8 K are treated as duplicates or conflicts conservatively. Repeating an exact value is flagged and collapsed. Independent replicates need separate adjudication before import.

## Reading the classifications

| Classification | Meaning |
|---|---|
| MEASURED | Exact approved endpoint observations within matching tolerance |
| INTERPOLATED | Local two-point line in log10 x vs K inside measured support. Reciprocal-K alternative shown |
| EXTRAPOLATED | Query lies outside support. Display alternative estimates for review only |
| MODEL-PREDICTED | Reserved for research forecasts. Disabled in this workflow |
| INSUFFICIENT EVIDENCE | Missing anchors or failed joint decision evidence |
| EXCLUDED BY USER RESTRICTION | Denied solvent, site restriction or target outside reviewed window |
| INVALID SCIENTIFIC INPUT | Parseable campaign with invalid row, conflict, identity, mass or bound |
| UNRESOLVED SCIENTIFIC ASSUMPTION | Incomplete identity, phase, method evidence or unsupported anchor window |

Exact readings take priority. Otherwise the nearest enclosing segment, or closest outer segment for diagnostic extrapolation, supplies both curves. The less supported endpoint determines the overall evidence class. The spread is not an uncertainty interval. Even a measured point can have insufficient joint evidence. Resolve warnings and retain site-specific records before interpretation.
