# Parallel equilibrium calculations

Rayon pools are constructed outside timing. Each worker computes constant-inventory equilibrium recovery in its own output slot. A fixed-order serial sum is included and matches across all powers and intermediate counts. The test checks aggregate repeatability, not a complete bitwise output comparison. Nine repetitions after warm-up per configuration. [Raw nanoseconds](../../benchmarks/phase_4bcd/kernels.csv).

| Workers | 1k ms | 100k ms | 1M ms | 1M speedup | Efficiency |
|---:|---:|---:|---:|---:|---:|
|1|.0246|1.626|16.194|1.00|100%|
|2|.0167|.889|8.688|1.86|93%|
|4|.0195|.484|4.815|3.36|84%|
|6|.0179|.428|4.024|4.02|67%|
|8|.0234|.370|3.910|4.14|52%|
|12|.0243|.412|3.329|4.86|41%|

The once-through sum, scheduling overhead, memory traffic and shared physical cores are plausible bottlenecks. No bandwidth or lock-counter attribution. One-worker Rayon is the denominator. The 1k savings are single-digit microseconds and do not justify changing the small reviewed desktop workflow. Keep computation on its existing background worker and avoid nested pools.
