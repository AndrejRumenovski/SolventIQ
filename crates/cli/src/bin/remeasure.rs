//! P4. A fixed assay allowance for targeted cold checks.
//! Compare the same specimens, clips and measurement replacement across all rules.
use anyhow::{ensure, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use solventiq_cli::potential;
use std::{collections::BTreeMap as Map, fs::File};
struct Point {
    solvent: String,
    pred: f64,
    truth: f64,
    width: f64,
}
fn recovery(lx: f64, xh: f64) -> f64 {
    if lx >= xh.log10() {
        0.
    } else {
        potential(10f64.powf(lx), xh).unwrap().max(0.)
    }
}
fn score(panels: &[Vec<Point>], rule: &str, iterations: usize) -> Value {
    let (mut n, mut win, mut seen, mut targeted, mut failures) = (0, 0, 0, 0, 0);
    let (mut loss, mut mae) = (0., 0.);
    for trial in 0..iterations {
        for p in panels {
            let k = if rule == "none" {
                0
            } else {
                (p.len() / 5).max(1)
            };
            let mut ix = (0..p.len()).collect::<Vec<_>>();
            if rule == "uniform" {
                ix.sort_by_cached_key(|&i| Sha256::digest(format!("{trial}\t{}", p[i].solvent)));
            } else {
                let rank = |i: usize| match rule {
                    "widest" => p[i].width,
                    "lowest" => -p[i].pred,
                    _ => p[i].pred,
                };
                ix.sort_by(|&a, &b| {
                    rank(b)
                        .total_cmp(&rank(a))
                        .then_with(|| p[a].solvent.cmp(&p[b].solvent))
                });
            }
            n += 1;
            seen += k;
            let mut scores = p.iter().map(|x| x.pred).collect::<Vec<_>>();
            let fail = |x: &Point| (x.truth - x.pred).abs() > 0.05;
            failures += p.iter().filter(|x| fail(x)).count();
            for &i in &ix[..k] {
                targeted += usize::from(fail(&p[i]));
                scores[i] = p[i].truth;
            }
            mae += scores
                .iter()
                .zip(p)
                .map(|(v, x)| (x.truth - v).abs())
                .sum::<f64>()
                / p.len() as f64;
            let choice = (0..p.len())
                .min_by(|&a, &b| {
                    scores[b]
                        .total_cmp(&scores[a])
                        .then_with(|| p[a].solvent.cmp(&p[b].solvent))
                })
                .unwrap();
            let best = p.iter().map(|x| x.truth).reduce(f64::max).unwrap();
            win += usize::from(best == p[choice].truth);
            loss += best - p[choice].truth;
        }
    }
    json!({"panels":n/iterations,"per_replay":seen/iterations,"failures":failures/iterations,"mean_failures_detected":targeted as f64/iterations as f64,"recall":targeted as f64/failures as f64,"mean_panel_mae":mae/n as f64,"top1":win as f64/n as f64,"regret":loss/n as f64})
}
fn main() -> Result<()> {
    let radius = serde_json::from_reader::<_, Value>(File::open(
        "experiments/transfer/identified/results.json",
    )?)?["two_point"]["radius_90"]
        .as_f64()
        .unwrap();
    let mut m = Map::new();
    for r in csv::Reader::from_path("experiments/transfer/identified/predictions.csv")?.records() {
        let r = r?;
        if &r[5] != "test" {
            continue;
        }
        let key = (
            r[0].to_string(),
            r[1].to_string(),
            r[2].to_string(),
            r[6].to_string(),
            r[8].to_string(),
        );
        let h = r[11].parse::<f64>()?;
        let y = r[12].parse::<f64>()?;
        ensure!(y < 0. && h > 0. && h < 1.);
        let width = recovery(y - radius, h) - recovery(y + radius, h);
        ensure!(width >= 0.);
        m.entry(key).or_insert_with(Vec::new).push(Point {
            solvent: r[3].to_owned(),
            truth: r[13].parse::<f64>()?.max(0.),
            pred: recovery(y, h),
            width,
        });
    }
    let p = m.into_values().filter(|g| g.len() >= 3).collect::<Vec<_>>();
    ensure!(p.len() == 411);
    let mut out = Map::new();
    for rule in ["none", "widest", "highest", "lowest", "uniform"] {
        out.insert(
            rule,
            score(&p, rule, if rule == "uniform" { 256 } else { 1 }),
        );
    }
    std::fs::write(
        "experiments/transfer/remeasure.json",
        serde_json::to_string_pretty(&out)?,
    )?;
    Ok(())
}
#[test]
fn physical_bounds() {
    assert_eq!(recovery(0., 0.1), 0.);
    assert_eq!(recovery(-1., 0.1), 0.);
    assert!((recovery(-1., 0.25) - 2. / 3.).abs() < 1e-12);
}
