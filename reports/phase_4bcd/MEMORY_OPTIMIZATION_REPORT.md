# Storage and resident memory

Median process peak for 20k repeated rows fell 160,236 → 103,360 KiB (−35.5%). The export changes reduce temporary object retention. GNU peak RSS includes code, libraries, stack and heap, with no allocator trace or exact object-count estimate. The retained raw input, mapped ledger and snapshot still consume memory. No change to the 20k interactive cap.

The streaming CSV probe reuses a StringRecord over a memory-backed repeated prefix of BigSolDB and parses x with range checks. Medians were .220, 2.150, 21.004 and 209.369 ms for 1k, 10k, 100k and 1M rows. Input assembly and physical disk are excluded. Suite process peak 200,372 KiB includes the assembled bytes. These observations support streaming parser reuse. They do not justify an ingestion SLA, full-scale identity resolution claim or training sample count.

The existing ingestion crate already uses Arrow/Parquet for analytical paths. Keep original bytes and hashes, immutable session JSON and columnar research storage separate. Benchmark joins, partition pruning, update invalidation and memory mapping against a representative authorized collection before replacing that architecture.
