# Prediction and preprocessing cost

With 52,739 training rows, A used 25 features, 1.212 s training, .092 s prediction and 12,229,889 serialized bytes. G19 used 68 features, 2.758 s, .190 s and 30,699,118 bytes. Batch prediction includes calibration and comparison rows. Encoding both partitions .0143 vs .0456 s. JSON reload .0233 vs .0578 s. Prediction equality after reload was exact with float round-trip enabled. Timing is a single instrumented fit per trial. The development job peaked at 388,544 KiB including data ingestion and 19 serial fits. No per-model RSS attribution.

Medians of the separate microbenchmark were .532 ms per 1k small SMILES parses, 12.25 ms per 1k graph/feature/fingerprint calls, 10.12 ms per 1k 13-member panel constructions with ten updates and one estimate, 4.34 ms per 10k conformal sorts of length 200. Synthetic cycling or repeated inputs. These are not synchronized model service latencies.

Keep private research JSON and prior safetensors under data/processed. The public desktop interface loads neither model weights nor customer-specific training executables.
