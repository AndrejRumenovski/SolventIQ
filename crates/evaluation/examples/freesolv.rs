//! Read FreeSolv database.txt piped from the pinned archive.
use anyhow::{ensure, Result};
use std::{
    collections::HashSet,
    io::{self, BufRead},
};
fn main() -> Result<()> {
    let mut ids = HashSet::new();
    let mut data = vec![];
    for line in io::stdin().lock().lines() {
        let s = line?;
        if s.starts_with('#') || s.trim().is_empty() {
            continue;
        }
        let v: Vec<_> = s.split(';').map(str::trim).collect();
        ensure!(v.len() >= 7 && ids.insert(v[0].to_owned()));
        let (e, p) = (v[3].parse::<f64>()? * 4.184, v[5].parse::<f64>()? * 4.184);
        ensure!(e.is_finite() && p.is_finite());
        data.push((e, p));
    }
    ensure!(data.len() == 642);
    let n = data.len() as f64;
    let avg = |f: fn(f64, f64) -> f64| data.iter().map(|&(e, p)| f(e, p)).sum::<f64>() / n;
    let (a, b) = (avg(|e, _| e), avg(|_, p| p));
    let r = (avg(|e, p| e * p) - a * b)
        / ((avg(|e, _| e * e) - a * a) * (avg(|_, p| p * p) - b * b)).sqrt();
    let mut w = csv::Writer::from_path("benchmarks/freesolv.csv")?;
    w.write_record([
        "metric",
        "n",
        "v052_replay",
        "v05_reported",
        "v05_quoted_uncertainty",
        "within_quoted_band",
    ])?;
    for (name, value, target, u) in [
        ("bias_kJ_mol", avg(|e, p| p - e), 1.3, 0.3),
        ("rmse_kJ_mol", avg(|e, p| (e - p).powi(2)).sqrt(), 6.4, 0.3),
        ("mae_kJ_mol", avg(|e, p| (e - p).abs()), 4.7, 0.2),
        ("pearson", r, 0.933, 0.008),
    ] {
        w.serialize((
            name,
            data.len(),
            value,
            target,
            u,
            (value - target).abs() <= u,
        ))?;
    }
    w.flush()?;
    Ok(())
}
