# Proposed product boundary

Use a local Rust executable first. Keep the public benchmark fixtures and optional FeOs experiment outside the delivered customer binary. Phase 1 is a set of research executables, without a production service.

| Boundary | Input and output contract | Gate |
|---|---|---|
| Data, schema, provenance | Immutable source digests and ordinals to versioned records, Arrow batches, Parquet and quarantine | Preserve units, concentration basis, uncertainty, method, DOI, phase and unresolved identity. Reconcile counts and replay interrupted batches. |
| Chemistry | Source structure to validated graph, typed descriptor version and candidate identity | Keep salts, charge, stereo, form and original strings distinct. Stop on unknown structures. |
| Thermodynamics and empirical models | Kelvin, fraction, reference state and source-qualified parameters to a value or explicit failure | Bound roots, reject invalid domains and expose convergence. Never silently replace missing activity data. |
| ML, solubility, mixtures and uncertainty | Approved weights, feature order, training provenance, composition basis and optional anchors to point, interval and scope | Require group validation, endpoint checks, novelty flags and abstention on invalid outputs. |
| Crystallization and optimization | Qualified curves plus explicit permitted solvents and constraints to equilibrium balances and ranked candidates | Require approval of chemical restrictions. Leave kinetics, safety and operating instructions to validated external procedures. |
| Local CLI and exports | Versioned job manifest to structured report, exclusions and model card | Never embed customer structures in argv, diagnostic output or generic filenames. |

Each released model needs a versioned schema with units, algorithm and feature hashes, allowed conditions and extrapolation policy, training and calibration digests, seed, data-rights snapshot, lockfile and compiler, evaluation cohort, acceptance thresholds and artifact digest. Verify against an approved artifact list before deserialization. Keep previous versions available for rollback. Build in isolation with locked dependencies, compare tolerance-qualified fixtures and repeat grouped benchmarks before promotion. Keep customer-specific recalibration isolated and reversible.

After an authorized pilot, consider a customer-managed Axum service with Tokio handling I/O and bounded Rayon workers for computation. Separate tenants and job stores. Avoid nested unbounded pools. Test cancellation, deterministic order, batch limits, memory and p95 latency under realistic concurrent workloads. Optional PyO3 should forward typed arrays to identical Rust entry points with reference parity tests. A Python runtime would be needed only by users choosing that binding. Service and binding work awaits demonstrated need.
