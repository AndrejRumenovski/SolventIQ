# Baseline and regression contract

[Host](../../benchmarks/phase_4bcd/host.txt) • Ryzen 5 5600G, 6 physical / 12 logical CPUs, 30 GiB visible, RTX 3060 12 GiB, Ubuntu 26.04.1, rustc 1.97.0 LLVM 22. Portable release, locked dependencies. No fixed CPU clocks or isolation guarantee.

The archived source bd682fe matches the 6625d40 product code. Its clean [single-pass replay](../../benchmarks/phase_4bcd/baseline.log) returned 0.48 s and 160,156 KiB at 20k compared with the earlier 0.46 s. This is a repeated 22-row synthetic file with unique source IDs. No newly measured chemistry. Start to exit includes reading, schema checks, normalization, deduplication, fits, balances, revision, two reports and file synchronization. Temporary filesystem outputs, no human interaction. No GUI frame or cold disk claim.

[Paired process runs](../../benchmarks/phase_4bcd/paired.csv) alternate old and new. Omit pair zero as warm-up. Nine measured pairs per size. Wall time from GNU date includes measurement wrapper, so small timings differ from monotonic Python subprocess timings. User and system CPU rounded by GNU time and block counts retained. Raw counters may be zero on tmpfs. Medians, range and population SD are in [reference.json](../../benchmarks/phase_4bcd/reference.json) in **ms**, despite inherited timing keys ending in ns or us. Nine runs do not characterize rare tails.

The regression script alerts at >15% increase in 20k median wall or peak RSS, allowing room above the observed run range. Repeat on matching idle hardware. Require exact scientific field equality at defaults. The clean-release repeat measured 265.57 ms and 103,264 KiB, within the threshold. No extrapolation to other hosts.

| Repetition at 20k | Old ms | New ms | Old KiB | New KiB | New export ms |
|---|---:|---:|---:|---:|---:|
| Initial comparison |471.883|260.881|160236|103360|96.404|
| Clean build |474.471|265.567|160124|103264|98.134|
| Final PDF label fix |472.418|264.369|160004|103252|95.549|

The scorecard preserves the initial experiment. The [final release pairs](../../benchmarks/phase_4bcd/release_pairs.csv) give a 1.79× process ratio. [Alert check](../../benchmarks/phase_4bcd/regression-final.log). Final medians are within 1.4% of initial wall time and 0.2% of initial RSS.
