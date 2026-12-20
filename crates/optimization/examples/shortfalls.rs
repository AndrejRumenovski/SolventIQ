//! Post hoc paired component resampling from O1. No refitting or threshold selection.
use anyhow::{ensure, Result};
use serde_json::json;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
const BASE: &str = "research/optimization";
fn main() -> Result<()> {
    let mut lookup = Map::new();
    for (idx, r) in csv::Reader::from_path("experiments/transfer/identified/predictions.csv")?
        .records()
        .enumerate()
    {
        let r = r?;
        lookup.insert(idx + 1, r[4].to_string());
    }
    let mut summary = Map::new();
    for f in [0.5, 0.75, 0.9] {
        let mut shortfalls: Map<String, Vec<f64>> = Map::new();
        let mut paired: Map<&str, [i32; 3]> = Map::new();
        let mut unique = Set::new();
        for r in csv::Reader::from_path(format!(
            "{BASE}/retrospective_screening_experiments/decisions.csv"
        ))?
        .records()
        {
            let r = r?;
            if r[1].parse::<f64>()? != f {
                continue;
            }
            let method = &r[2];
            let gaps = shortfalls.entry(method.to_string()).or_default();
            if !r[4].is_empty() && &r[9] == "false" {
                let gap = f - r[5].parse::<f64>()?;
                ensure!(gap > 0.);
                gaps.push(gap);
            }
            if !r[3].is_empty() && matches!(method, "two_point" | "hot_only") {
                ensure!(unique.insert((r[0].to_owned(), method.to_owned())));
                let n = paired.entry(&lookup[&r[3].parse::<usize>()?]).or_default();
                n[0] += i32::from(method == "two_point");
                n[1] += i32::from(method == "hot_only");
                if &r[7] == "true" {
                    n[2] += if method == "two_point" { 1 } else { -1 };
                }
            }
        }
        ensure!(paired.values().all(|r| r[0] == r[1] && r[0] > 0));
        let mut gaps = Map::new();
        for (k, mut v) in shortfalls {
            v.sort_by(f64::total_cmp);
            let n = v.len();
            let median = if n == 0 {
                None
            } else {
                Some((v[n / 2] + v[(n - 1) / 2]) / 2.)
            };
            gaps.insert(k,json!({"violations":n,"median_gap":median,"max_gap":v.last(),"gap_over_five_points":v.iter().filter(|&&v|v>0.05).count()}));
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
                let [count, _, diff] = z[((u128::from(seed) * z.len() as u128) >> 64) as usize];
                n += count;
                d += diff;
            }
            diffs.push(f64::from(d) / f64::from(n));
        }
        diffs.sort_by(f64::total_cmp);
        let mean = f64::from(z.iter().map(|g| g[2]).sum::<i32>())
            / f64::from(z.iter().map(|g| g[0]).sum::<i32>());
        summary.insert(f.to_string(),json!({"shortfalls":gaps,"components":z.len(),"hit_rate_difference":mean,"descriptive_interval":[diffs[249],diffs[9749]]}));
    }
    std::fs::write(
        format!("{BASE}/retrospective_screening_experiments/shortfalls.json"),
        serde_json::to_string_pretty(&summary)?,
    )?;
    Ok(())
}
