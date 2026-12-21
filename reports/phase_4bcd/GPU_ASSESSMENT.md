# Accelerator boundary

Recompiled the existing Linux CUDA driver probe from research/phase_2/gpu.rs against the RTX 3060. Five process launches, each 40 computations on 1,048,576 repeated historical input vectors. f64 two-anchor log interpolation, zero maximum observed difference. [Five rows](../../benchmarks/phase_4bcd/gpu.csv).

Median CPU 2.063 ms, device resident .155 ms, device including copies 4.300 ms per pass, setup 134.78 ms. The first setup was about 608 ms. A 40 MiB input plus 8 MiB output is nominal payload, not a measured device high-water mark. Synchronization is included in the probe. Separate driver transfer directions, power and peak allocation were not instrumented. Driver/process setup may dominate. This is one workload and fixed-size shape.

No ordinary desktop acceleration justified. Neural training, embedding and long resident pipelines could behave differently. CPU remains the only required backend. The optional CUDA FFI predates this work and stays isolated.
