//! Weighted commercial decision analysis. The inputs are judgements, not market observations.
use anyhow::{ensure, Result};
use serde_json::json;
use std::collections::BTreeMap;
const BASE: [f64; 6] = [25., 20., 20., 15., 10., 10.];
const NAMES: [&str; 6] = [
    "data",
    "science",
    "demand",
    "differentiation",
    "revenue",
    "solo",
];
fn score(s: &[f64; 6], w: &[f64; 6]) -> f64 {
    20. * s.iter().zip(w).map(|(a, b)| a * b).sum::<f64>() / w.iter().sum::<f64>()
}
fn main() -> Result<()> {
    let mut matrix = BTreeMap::new();
    for rec in csv::Reader::from_path("reports/opportunity_inputs.csv")?.records() {
        let r = rec?;
        let mut s = [0.; 6];
        for j in 0..6 {
            s[j] = r[j + 1].parse()?;
            ensure!((0.0..=5.0).contains(&s[j]) && !r[j + 7].is_empty());
        }
        ensure!(matrix.insert(r[0].to_owned(), s).is_none());
    }
    ensure!(matrix.len() == 8);
    let mut w = csv::Writer::from_path("reports/opportunity_scores.csv")?;
    w.write_record([
        "product",
        "weighted_100",
        "minimum_weight_stress",
        "maximum_weight_stress",
        "ties_or_wins_of_64",
        "unique_wins_of_64",
        "lowest_one_point",
        "highest_one_point",
    ])?;
    let mut all = vec![];
    for (name, s) in &matrix {
        let mut wins = 0;
        let mut unique = 0;
        let mut range = [100_f64, 0_f64];
        for mask in 0..64 {
            let weights =
                std::array::from_fn(|j| BASE[j] * if mask & (1 << j) == 0 { 0.5 } else { 1.5 });
            let x = score(s, &weights);
            let best = matrix
                .iter()
                .filter(|(k, _)| *k != name)
                .map(|(_, v)| score(v, &weights))
                .reduce(f64::max)
                .unwrap();
            wins += usize::from(x >= best);
            unique += usize::from(x > best);
            range[0] = range[0].min(x);
            range[1] = range[1].max(x);
            all.push(json!({"product":name,"mask":mask,"weights_before_normalization":weights,"score":x,"best_other":best}));
        }
        let mut lo = 100_f64;
        let mut hi = 0_f64;
        for j in 0..6 {
            for delta in [-1., 1.] {
                let mut d = *s;
                d[j] = (d[j] + delta).clamp(0., 5.);
                let x = score(&d, &BASE);
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
        w.serialize((
            name,
            score(s, &BASE),
            range[0],
            range[1],
            wins,
            unique,
            lo,
            hi,
        ))?;
    }
    w.flush()?;
    std::fs::write(
        "reports/sensitivity.json",
        serde_json::to_string_pretty(&json!({"criteria":NAMES,"base":BASE,"scenarios":all}))?,
    )?;
    Ok(())
}
#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn known_weights() {
        assert_eq!(score(&[5.; 6], &BASE), 100.);
        assert_eq!(score(&[5., 0., 0., 0., 0., 0.], &BASE), 25.);
        assert_eq!(score(&[1.; 6], &BASE), 20.);
    }
}
