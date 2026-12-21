# Export dominated the measured workload

In the baseline replay export used 319 of about 480 ms at 20k. The hot path converted an entire graph through a dynamic JSON tree, allocated an individual string per PDF character and held serialized page bodies during final assembly. The update serializes borrowed typed fields directly, borrows ordinary printable text, escapes PDF delimiters in one pass, reserves final capacity and consumes objects while writing. No precision or unsafe change.

Paired 20k report median 304.648 → 96.404 ms, a 3.16× improvement. Analysis changed 84.351 → 83.873 ms and snapshot 28.793 → 28.750 ms. End-to-end median 471.883 → 260.881 ms (1.81×, −44.7%). This isolates the main stage rather than attributing causality to any one micro-change. Numeric fields were compared in 40 pairs twice. Report pagination varies with new model and bound diagnostics. The PDF escaping test covers parentheses, backslash, Unicode and newlines.

The optional NRTL isotherm caches only fixed parameters and rejects cross-temperature use. No explicit SIMD, approximate floating point or machine-dependent feature flags added. Most desktop work here did not warrant a persistent thread pool.
