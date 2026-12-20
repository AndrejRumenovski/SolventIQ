# SolventIQ | local campaign state

**20 December 2026.** All 18 specialist workstreams delivered work and structured handoffs. The ten requested research rounds and follow-up sensitivity checks were run. Phase 1 ends in a **decision to defer a product build**. Evidence gaps and blocked acquisitions remain open. This does not authorize release, outreach, manufacturing, paid work or experiments.

## Resume here

1. Read [executive decision](reports/executive_summary.md), [independent audit](research/audit/independent_audit.md) and [lead response](reports/audit_response.md). Consult [remaining blockers](BLOCKERS.md).
2. Verify the pinned local data and results with `bash scripts/check.sh`. This uses the existing derived data. For a new checkout follow README.md. Do not refetch verified files or combine old and new release counts.
3. Use [the registry](TASK_REGISTRY.json) to find the owning handoff. Each completed-with-limits status identifies residual research, distinct from a missing deliverable. Review [the roadmap](MASTER_ROADMAP.md) and [Phase 2 gates](reports/phase_2_handoff.md) before any new work.
4. The first new external evidence needed is owner-authorized historical workflow data, an agreed incumbent comparator and credible economics. No such authorization or data is recorded. No background jobs or outbound communications are required to resume.

## What is local

- The GitHub repository remains at the clean initialization 7b5bdd9. All campaign commits are local. Do not push this material.
- Originals, generated Parquet parts, quarantines, fitted weights and the internal raw TAR are ignored by Git. The checked-in manifest covers 73 payloads totaling 741,302,534 bytes. Supporting metadata and catalogs are included separately in the TAR. Restricted sources have separate disposition records.
- Rust production-path code, numerical verification fixtures, reports and review results are tracked. The independent references and document generation are optional. The raw archive can be checked against reports/verification/archive.sha256.
- [Decision record](DECISION_LOG.md) tracks the analytical changes. SHA-256 files cover data, benchmark outputs, chosen configurations and supporting comparisons. Environment and performance measurements are host-specific.
