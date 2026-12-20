//! Same anchors as O1. Change only predictor, evaluate against the original panel assignments.
use anyhow::{ensure, Result};
use serde_json::json;
use solventiq_optimization::*;
use std::collections::BTreeMap as Map;
const BASE: &str = "research/optimization";
fn main() -> Result<()> {
    let mut mw = Map::new();
    for r in csv::Reader::from_path("research/identity/molecule_validation_results.csv")?.records()
    {
        let r = r?;
        if &r[9] == "ok" {
            mw.insert(r[0].to_owned(), r[12].parse::<f64>()?);
        }
    }
    let mut panels = Map::<_, Vec<_>>::new();
    for (idx, r) in csv::Reader::from_path("experiments/transfer/identified/predictions.csv")?
        .records()
        .enumerate()
    {
        let r = r?;
        if &r[5] != "test" {
            continue;
        }
        let num = |i: usize| r[i].parse::<f64>();
        let (c, m, h, mid, hot) = (num(6)?, num(7)?, num(8)?, num(10)?, num(11)?);
        let logx = mid.log10() + (hot.log10() - mid.log10()) * (c - m) / (h - m);
        ensure!(logx.is_finite());
        let obj = |x| Objective::new(hot, x, mw[&r[3]], mw[&r[1]]);
        let predicted = obj(10f64.powf(logx).min(hot))?;
        let truth = obj(num(9)?)?;
        panels
            .entry((
                r[0].to_owned(),
                r[1].to_owned(),
                r[2].to_owned(),
                c.to_bits(),
                h.to_bits(),
            ))
            .or_default()
            .push((idx + 1, r[3].to_owned(), r[4].to_owned(), truth, predicted));
    }
    let panels = panels
        .into_values()
        .filter(|p| p.len() >= 3)
        .collect::<Vec<_>>();
    let mut output = Map::new();
    for floor in [0.50, 0.75, 0.90] {
        let mut paired = Map::<&str, [i32; 2]>::new();
        let (mut hit, mut both, mut recip, mut feasible, mut chosen, mut fail) = (0, 0, 0, 0, 0, 0);
        let mut gaps = Vec::new();
        for r in csv::Reader::from_path(format!(
            "{BASE}/retrospective_screening_experiments/decisions.csv"
        ))?
        .records()
        {
            let r = r?;
            if r[1].parse::<f64>()? != floor || &r[2] != "two_point" {
                continue;
            }
            let p = &panels[r[0].parse::<usize>()? - 1];
            let t = p.iter().map(|x| (x.1.as_str(), x.3)).collect::<Vec<_>>();
            let pred = p.iter().map(|x| (x.1.as_str(), x.4)).collect::<Vec<_>>();
            let pick = |c: &[(&str, Objective)]| -> Result<Option<usize>> {
                Ok(
                    rank(c, floor, Criterion::MinimumCharge, Domain::HistoricalOnly)?
                        .first()
                        .copied(),
                )
            };
            let best = pick(&t)?;
            let sel = pick(&pred)?;
            ensure!(best.map(|i| p[i].0) == r[3].parse::<usize>().ok());
            if let Some(i) = sel {
                chosen += 1;
                if t[i].1.recovery() < floor {
                    fail += 1;
                    gaps.push(floor - t[i].1.recovery());
                }
            }
            if let Some(b) = best {
                let good = sel.is_some_and(|i| {
                    t[i].1.recovery() >= floor && t[i].1.charge() == t[b].1.charge()
                });
                let previous = r[7].parse::<bool>()?;
                feasible += 1;
                hit += i32::from(good);
                recip += i32::from(previous);
                both += i32::from(previous && good);
                let cluster = paired.entry(&p[0].2).or_default();
                cluster[0] += 1;
                cluster[1] += i32::from(previous) - i32::from(good);
            }
        }
        let z = paired.into_values().collect::<Vec<_>>();
        let mut seed = 20261220_u64;
        let mut diffs = vec![];
        for _ in 0..10000 {
            let (mut n, mut d) = (0, 0);
            for _ in 0..z.len() {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let [count, diff] = z[((u128::from(seed) * z.len() as u128) >> 64) as usize];
                n += count;
                d += diff;
            }
            diffs.push(f64::from(d) / f64::from(n));
        }
        diffs.sort_by(f64::total_cmp);
        gaps.sort_by(f64::total_cmp);
        let median = if fail > 0 {
            Some((gaps[(fail - 1) / 2] + gaps[fail / 2]) * 0.5)
        } else {
            None
        };
        output.insert(floor.to_string(),json!({"oracle_feasible":feasible,"direct_selected":chosen,"direct_violations":fail,"direct_median_shortfall":median,"direct_max_shortfall":gaps.last(),"direct_hits":hit,"reciprocal_hits":recip,"both_hit":both,"components":z.len(),"delta":f64::from(recip-hit)/f64::from(feasible),"descriptive_interval":[diffs[249],diffs[9749]]}));
    }
    std::fs::write(
        format!("{BASE}/retrospective_screening_experiments/direct.json"),
        serde_json::to_string_pretty(&output)?,
    )?;
    Ok(())
}
