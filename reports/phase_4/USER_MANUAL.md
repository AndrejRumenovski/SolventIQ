# Operating a review
Read INSTALLATION_GUIDE.md first. Use the bundled synthetic example. No customer records are authorized.

## Create and manage
1. Projects opens the training case. Scroll to Local library for New project, Duplicate, Create backup or Archive, or click a revision to reopen. Opening a .siq via path or file drop imports a copy into memory. Save revision writes a new independent portable .siq. Use Export portable project to create a labeled backup. Restore by opening it and saving a separate revision. Export destinations are always local to the configured library in desktop mode.
2. In Settings set name, compound, campaign, description, exact neutral SMILES, molar mass in g/mol, form, method, batch, bounds on temperature and analysis objective. Mark training records simulated. Data origin locks after import. Add solvents, set IDs first, display labels and structure, molar mass, optional price per kg and permission. Expand Document assumptions, enter the evidence reference and supported window and record only independently verified checks. Each solvent ID and chemical identity must be unique. Keep unknowns unresolved. New candidates start excluded. Documented checks are user declarations.
3. Experimental data accepts a pasted path or dropped local file. Open file, review the first two records and field mappings. Append distinct records, or explicitly replace all current sources with the corrected complete series. Both preserve the preceding state as a before revision. On failure the prior session remains. Attach only stores supporting bytes without executing them. Correct source ambiguities upstream. Never alter an original. Import a corrected version and note the reason.

## Input contract
Use workbench/example/measurements.csv as template. CSV is UTF-8 with headers. JSON must be an array of flat objects. XLSX requires a single worksheet of values. No macros, formula evaluation, sparse extremes or untrusted files. Up to 8 MiB per file, 32 MiB total encoded bodies, 64 columns, 512 bytes per cell, 20,000 mapped rows, 128 candidates, 64 sources and 64 attachments. Snapshot and each export up to 96 MiB.

| Required columns | Meaning |
|---|---|
| source_id, solute, solvent_id, solvent | Unique observation key, solute SMILES, candidate key, solvent SMILES |
| form, batch, method | Exact campaign values |
| temperature, temperature_unit | Number in K or degC |
| value, unit, qualifier | Exact result with unit x or g/kg_solvent and qualifier = |

Optional columns are provenance, replicate, u_x (absolute uncertainty in x only), preparation, analytical, solute_g_mol, solvent_g_mol, equilibrium (true required when supplied), kind (measured or simulated). Classify the entire session correctly if kind is absent. Never mix origins. Recognized metadata cannot be silently unmapped. Not supported are salts, mixtures, pH corrections, censored values, volume concentration and unverified phase changes. Check the site's specific rules. A valid parser result cannot authenticate chemical identity.

## Interpret
Run analysis after edits. Red blocks indicate invalid or missing evidence, amber flags require review and limits record restrictions. A repeated identical condition counts once for fitting. Conflicting replicates halt that candidate until adjudicated. A global undeclared ID or reused source ID stops import. Plot circles denote input locations, bars use supplied u_x. Tables retain replicates and residuals. In the demo MEASURED describes exact endpoint support within simulated data. INTERPOLATED combines bracketing inputs. EXTRAPOLATED is shown only as a labeled diagnostic outside the plot. No calibrated prediction interval. MODEL-PREDICTED cross-solvent values are unavailable. Derived mass balances are theoretical.

Use the Solvent comparison objective menu, rerun after editing, click headers to sort and click IDs for details. Check floor, inventory and gross ceiling individually. Pareto flags concern point estimates only. In Crystallization edit feed mol and loading and inspect sensitivities. Experimental planning identifies missing evidence. Save a decision snapshot before follow-up, import the actual outcome and record conclusions in Reports. Rerun after editing notes. Export PDF + JSON includes confidential originals in JSON and detailed source values in PDF. Match the shared time key. The PDF escapes non-ASCII labels. JSON retains the original text.
