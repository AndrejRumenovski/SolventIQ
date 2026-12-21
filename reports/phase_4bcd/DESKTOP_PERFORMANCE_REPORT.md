# Workbench 0.4.1 rehearsal

The local Linux binary imported a synthetic CSV, mapped fields, computed, saved, exported, restarted, reloaded and reproduced the same analysis via the batch CLI under a private Xvfb display. Repeated after switching to reciprocal interpolation. See [default log](../../benchmarks/phase_4bcd/gui.log), [reciprocal log](../../benchmarks/phase_4bcd/reciprocal.log) and [screens](../../benchmarks/phase_4bcd/screens/). A separate Calc control checked XLSX ingestion and rejected a calculated workbook as raw data.

Manual analysis now reports rows read and allows cooperative cancellation through the validation and per-candidate stages. A parsing call already in progress runs to its next checkpoint. For persistence or export “Stop waiting” still detaches and writes may finish. No live training or unvalidated predictive controls. No interactive latency SLA, frame-rate measurement or analyst study. No Windows execution.

End-to-end median at 22, 1k, 5k and 20k rows was 7.46, 20.28, 69.99 and 260.88 ms including process and measurement wrapper. For the separate small worksheet benchmark the median was 3.49 ms with a different timing boundary. Reconciliation time by a human remains unknown.
