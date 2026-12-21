# 4C • How to find a useful speedup

## 1–3 • Question, data and method

Which operation actually slows a local scientist down? A project stores raw bytes, normalized readings, provenance, plots and a report. A premature rewrite of the equilibrium solver would leave most of the batch time intact. Measure the whole workflow, then its stages.

```
input bytes → map and validate → balances → revision → JSON + PDF
                                  84 ms      29 ms      305 ms
new export → borrow typed values → escape text once → 96 ms
```

Those are separate 20k medians. Process startup, file handling and synchronization are also paid. Do not force medians of individual stages to add up to the process median.

## 4–6 • Mathematical intuition, choice and assumptions

If a fraction f of total time becomes s times faster, total speedup is about 1/((1−f)+f/s). Here f≈305/472=.646 and s≈3.16. Predicted speedup 1.79× is close to the observed 1.81×. The export used to build a second tree of JSON values before turning it into bytes. Serializing references to the original fields removes copies. This preserves precision and ownership of the original project.

Another example is NRTL at fixed T. A term G=exp(−ατ) depends on the parameters at that temperature. Prepare once, reuse across compositions and reject a different T. For a 100,000-point evaluation 1.733/.415≈4.18. In the complete root solver only 5.489/3.125≈1.76 was realized. The remaining bracket work still costs time.

## 7–9 • Failure modes, software and processors

Caching with a stale temperature produces the wrong thermodynamics. Parallel sums can change low-order bits. Allocate one slot per output and reduce in a fixed order. Rust borrows prevent a writer from changing referenced fields during export. Cooperative cancellation checks progress between stages. Once a write begins, canceling the wait can leave the file on disk.

```
CPU       [ compute 2.06 ms ]
GPU       [ upload | .155 ms resident | download ] 4.30 ms
one-off   [ driver and setup 134.78 ms ] + work
```

Resident data favor arithmetic throughput. Short single-pass work pays for moving the inputs. With twelve CPU workers the million-balance speedup was 4.86×. Parallel efficiency is 4.86/12≈41%. The machine has six physical cores and work still includes a serial reduction. This does not diagnose bandwidth saturation.

## 10–12 • Test, interpret and prompt

Use release binaries, a warm-up pair, alternating order and nine more pairs per size. Require matching input digests, default scientific fields and known errors. Verify sample reports and rerun from a new build. A 15% alert at 20k asks for investigation. It does not define an acceptable experience for every user. Peak RSS measures the process, not just the heap. Repeated rows test capacity, while only independent systems can test chemical accuracy.

**Try this prompt**

> Time startup through durable export on the same synthetic projects before editing. Identify the largest stage. Remove one source of copying, preserve all f64 values, and compare JSON, PDF content, CPU time and peak RSS. Alternate release builds. Give a counterexample where more workers or a GPU slow the operation.

[Raw measurements](../../benchmarks/phase_4bcd/paired.csv) · [Next lesson](../phase_4d/LEARNING_GUIDE.md)
