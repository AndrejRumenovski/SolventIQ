//! Retrospective workload ledger, measured decision outcomes and optional user-supplied prices.
use anyhow::{ensure, Result};
use std::collections::BTreeMap as Map;
fn main() -> Result<()> {
    let path = "benchmarks/phase_2/final";
    let mut totals = Map::<_, [f64; 6]>::new();
    let mut n = 0;
    for r in csv::Reader::from_path("data/processed/phase_2/final/menus.csv")?.records() {
        r?;
        n += 1;
    }
    for r in csv::Reader::from_path("data/processed/phase_2/final/paths.csv")?.records() {
        let r = r?;
        let row = totals
            .entry((r[2].to_owned(), r[3].to_owned()))
            .or_default();
        for (d, i) in row.iter_mut().zip([4, 5, 9, 10, 11]) {
            *d += r[i].parse::<f64>()?;
        }
        row[5] += 1.;
    }
    let mut w = csv::Writer::from_path(format!("{path}/workload.csv"))?;
    w.write_record([
        "policy",
        "budget",
        "menus",
        "two_anchor_observations",
        "cold_checks",
        "checks_vs_exhaustive",
        "checks_vs_no_checks",
        "best",
        "failed",
        "valid",
        "abstain_feasible",
        "miss_best",
    ])?;
    for ((policy, budget), [k, h, f, v, m, t]) in totals {
        ensure!(k <= n as f64 && k >= 0.);
        w.serialize((
            policy,
            budget,
            t,
            n * 2,
            k,
            n as f64 - k,
            k,
            h,
            f,
            v,
            m,
            t - h,
        ))?;
    }
    Ok(())
}
