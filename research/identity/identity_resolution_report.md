# Chemical identity and validation | 20 December 2026

**Decision.** Keep the original representation and its source. Generate candidate aliases for review and split audits. Do not assign physical equivalence automatically. A chemical graph cannot recover an unspecified polymorph, the chemical species present at equilibrium, water content or sample history.

## Scope and observations

The Rust inventory reads both solute and solvent columns of [Krasnov et al., BigSolDB 2.2](https://zenodo.org/records/22648301) and [Malikov et al., MixtureSolDB](https://zenodo.org/records/18660057). Out of 1,972 distinct strings across both roles, 1,952 passed Chematic syntax and valence checks. Overlapping roles make the table nonadditive. Canonical counts omit failures and include RDKit-readable salts rejected by Rust.

| Role | Raw strings | Rust accepted | RDKit isomeric | Standard InChIKeys | Multifragments | Unassigned tetrahedral center present |
|---|---:|---:|---:|---:|---:|---:|
| Pure solute | 1,627 | 1,609 | 1,627 | 1,626 | 200 | 171 |
| Pure solvent | 217 | 216 | 215 | 215 | 0 | 27 |
| Binary solute | 810 | 806 | 810 | 809 | 150 | 85 |
| Binary solvent | 135 | 134 | 134 | 134 | 0 | 12 |

- The literal dash represents five solvent names across the sources. It occurs in 319 pure rows and 1,450 mixture solvent positions. Reject these as unresolved structures. The nominal 217 pure-solvent strings therefore cannot be interpreted as 217 unique identified structures. The ordering of two SMILES with a placeholder cannot define a physical system.
- Nineteen strings carrying tetracoordinate borate or hexafluorophosphate anions triggered conservative valence warnings. RDKit reads all 19. These affect 628 pure rows and 362 mixture rows. Retain them in a separate review queue. This discrepancy concerns toolkit support and provides no evidence that those compounds are chemically impossible.
- Across valid structures 244 strings represent multiple disconnected components, 222 contain at least one potential unassigned tetrahedral center, two have multiple nonempty CAS strings and five have multiple nonempty CID strings. These are flags. A dot could indicate salt, solvate, hydrate, or multiple components. Never drop a counterion or infer solution speciation from the written charge.
- Six RDKit isomeric groups have multiple input spellings. Removing stereochemistry and isotope information produces 37 groups with distinct isomeric representations. Four Standard InChIKeys map to multiple isomeric strings, including alternative imidazole proton positions in histidine. Standard InChI can normalize mobile hydrogen. This is not evidence of a hash collision. [InChI Trust](https://www.inchi-trust.org/about-the-inchi-standard/) describes identifier layers. Prefer full Standard InChI, source string and contextual evidence when investigating matches. Keep all protonation, isotope and tautomer candidates until adjudication.
- In P2 held-solute validation, test and train share zero RDKit isomeric strings and zero full Standard InChIKeys but seven nonisomeric strings. Test and calibration share one nonisomeric string. P1 test and calibration share two nonisomeric solute strings and no isomeric strings or full keys. P1 includes five unresolved solvent series in each partition. Audit them separately, leaving the original frozen run intact. Exact isolation does not establish extrapolation to distant structures.

## Implementation and measured agreement

The native crate uses [Chematic 1.3.10](https://crates.io/crates/chematic/1.3.10), pinned after checking the registry, Cargo source and [API](https://docs.rs/chematic/latest/chematic/). The release declares MIT OR Apache-2.0. The crate enables smiles, chem and fp. No pretrained solubility weights or external molecular corpus are used. This is research qualification limited to these inputs. Revalidate with each dependency change. All untrusted customer uploads would also need input bounds, resource isolation, element and charge policy, and format-specific review.

Rust parses one unannotated SMILES at a time, retains all fragments, rejects empty tokens, wildcards, annotations, parser errors and valence warnings. Candidate graph canonicalization limits search to 100,000 nodes and 1,000,000 automorphism checks, preserving input and reporting failure upon exhaustion. Explicit structure inputs with publication-local form labels are distinct even when fingerprints match. Missing form labels mean unresolved status and cannot justify linking batches. Mixture publication and phase information must be separately supplied before material matching.

For the 1,952 accepted inputs, RDKit 2026.09.3 re-read every Rust candidate as the same isomeric graph as the original. Recomputing the Rust 2,048-bit ECFP4 from each candidate changed zero fingerprints. This checks round-trip stability. The radius-two fingerprint is lossy and potentially stereo-insensitive. No RDKit fingerprint parity is claimed. Similarity is intersection bit count divided by union bit count, with zero for an empty union. No similarity threshold is an identity rule.

| Descriptor | Independent validation against RDKit | Tolerance |
|---|---|---|
| Average molar mass | Mean absolute difference 0.000519 g/mol, maximum 0.012 g/mol | 0.05 g/mol accommodates tabulation and rounding |
| Heavy atoms, H-bond donor and acceptor counts, rotors, net formal charge | Exact agreement | Exact integer equality |
| Crippen logP, dimensionless | Zero measured difference | 0.01 |
| Topological polar surface area | 448 disagreements against default RDKit, maximum 157.68 Å². Zero when including sulfur and phosphorus in both | 0.05 Å² |

Tolerances are cross-implementation diagnostics at reporting precision. Descriptor agreement cannot establish accuracy against measured logP or any solubility target. [RDKit documentation](https://www.rdkit.org/docs/RDKit_Book.html) describes the TPSA conventions. Preserve the failed default comparison and pin includeSandP=True in independent checks. [RDKit SMILES parameters](https://www.rdkit.org/new_docs/cppapi/namespaceRDKit.html) document isomeric output. Warnings about undefined stereo and charge rearrangement during InChI generation are expected and do not repair incomplete source chemistry.

## BitMako

The [public repository](https://github.com/AndrejRumenovski/bitmako) and its [MIT license](https://github.com/AndrejRumenovski/bitmako/blob/main/LICENSE) were inspected read-only. The README blob inspected was 165807b7da68a3a30446e93871dabbcce692702b. Its custom ECFP4 store uses 1,024 bits and 16 words. This project uses 2,048 bits and 32 words. Existing fingerprint indexes cannot be mixed. Candidate reuse is a future neighbor-search backend after versioning bit layout, hash parameters, aromaticity, charge and stereo conventions, rebuilding an index from cleared inputs, and comparing retrieval with exhaustive Tanimoto on a frozen query set including ties. The present inventory is small enough for a scan. Retain copyright and license notices if copying software and clear any corpus separately. No source was copied and no BitMako performance claims were adopted.

## Reproduction

From the repository root run the following commands. The reference script validates Rust results and uses the optional P1 prediction file if present. Production calculations have no Python dependency.

```sh
cargo test -p solventiq-chemistry
cargo clippy -p solventiq-chemistry --all-targets -- -D warnings
cargo build --release -p solventiq-chemistry
/usr/bin/time -f 'elapsed_seconds=%e max_rss_KiB=%M' target/release/solventiq-chemistry
.venv/bin/python research/identity/molecular_representation_tests/rdkit_reference.py
```

Four Rust integration tests cover syntax, valence, graphs, analytical ethanol checks, serialization, aliases, stereoisomers, charge, salts, isotope, hydration, tautomer and source form distinctions. Validation files include per-input counts and descriptors in molecule_validation_results.csv, independent InChI and descriptor values in independent_reference.csv, review groups in identity_review_queue.csv and aggregate comparisons in validation_summary.json. Rust scan timing in timing.txt is one local run including input and output. No comparative speedup is inferred.
