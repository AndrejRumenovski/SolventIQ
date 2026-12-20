//! Post hoc P2-D matched comparisons. Never refit on the test set.
use anyhow::{ensure, Result};
use solventiq_core::{Components, PURE};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
type Values = Map<String, Vec<(f64, f64)>>;
fn report(v: &Values) -> serde_json::Value {
    let mut mae = Vec::new();
    let mut groups = Vec::new();
    for rows in v.values() {
        let mut sum = 0.;
        let mut diff = 0.;
        for &(e, b) in rows {
            mae.push(e);
            sum += e;
            diff += e - b;
        }
        groups.push((rows.len(), sum, diff));
    }
    let n = mae.len();
    if n == 0 {
        return serde_json::Value::Null;
    }
    mae.sort_by(f64::total_cmp);
    let mut seed = 20261220u64;
    let mut interval = vec![];
    for _ in 0..10000 {
        let (mut k, mut sum) = (0, 0.);
        for _ in &groups {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let (m, _, d) = groups[((seed as u128 * groups.len() as u128) >> 64) as usize];
            k += m;
            sum += d;
        }
        interval.push(sum / k as f64);
    }
    interval.sort_by(f64::total_cmp);
    serde_json::json!({"n":n,"components":v.len(),"mae":mae.iter().sum::<f64>()/n as f64,"rmse":(mae.iter().map(|x|x*x).sum::<f64>()/n as f64).sqrt(),"median":(mae[n/2]+mae[(n-1)/2])/2.,"macro_mae":groups.iter().map(|&(n,sum,_)|sum/n as f64).sum::<f64>()/groups.len() as f64,"mae_minus_solvent":groups.iter().map(|g|g.2).sum::<f64>()/n as f64,"ci":[interval[249],interval[9749]]})
}
fn main() -> Result<()> {
    let mut mask = Set::new();
    for row in
        csv::Reader::from_path("research/quality/admissible_benchmark_datasets/pure.csv")?.records()
    {
        mask.insert(row?[0].parse::<usize>()?);
    }
    let graph = Components::read_pure()?;
    let mut raw = Map::new();
    for (idx, row) in csv::Reader::from_path(PURE)?.records().enumerate() {
        if mask.contains(&(idx + 1)) {
            raw.insert(idx + 1, row?);
        }
    }
    let mut out: Map<String, Values> = Map::new();
    let mut panels = Map::<_, Vec<(String, [f64; 5])>>::new();
    let mut forest = Map::new();
    let mut ml = csv::Reader::from_path("data/processed/ml/joint_predictions.csv")?;
    let names = ml.headers()?.clone();
    ensure!(&names[10] == "rf" && &names[5] == "solvent");
    for row in ml.records() {
        let r = row?;
        let id = r[0].parse::<usize>()?;
        if &r[1] != "0" {
            continue;
        }
        let Some(s) = raw.get(&id) else {
            continue;
        };
        let obs = r[4].parse::<f64>()?;
        ensure!((s[4].parse::<f64>()?.log10() - obs).abs() < 1e-9);
        let b = r[5].parse::<f64>()?;
        let key = graph.key(&s[0]);
        forest.insert(id, (r[10].parse::<f64>()?, b));
        for j in 5..=11 {
            let e = (r[j].parse::<f64>()? - obs).abs();
            out.entry(format!("ml_{}", &names[j]))
                .or_default()
                .entry(key.into())
                .or_default()
                .push((e, (b - obs).abs()));
        }
    }
    let mut solutes = Map::<_, Set<String>>::new();
    let mut invalid = Map::<_, usize>::new();
    let mut r = csv::Reader::from_path("experiments/pure_solvents/predictions.csv")?;
    ensure!(r.headers()?.get(7) == Some("ridge_T"));
    for row in r.records() {
        let v = row?;
        if &v[0] != "joint" {
            continue;
        }
        let Some(s) = raw.get(&v[1].parse::<usize>()?) else {
            continue;
        };
        let key = graph.key(&s[0]);
        let obs = v[2].parse::<f64>()?;
        let baseline = v[4].parse::<f64>()?;
        ensure!((s[4].parse::<f64>()?.log10() - obs).abs() < 1e-9);
        let (rf, rf_base) = forest[&v[1].parse::<usize>()?];
        panels
            .entry((
                s[12].to_owned(),
                s[0].to_owned(),
                s[13].to_owned(),
                s[1].parse::<f64>()?.to_bits(),
            ))
            .or_default()
            .push((s[3].to_owned(), [obs, baseline, v[7].parse()?, rf, rf_base]));
        for (domain, cols) in [
            ("all", &[4usize, 7][..]),
            ("dsc", &[4, 7, 11, 12]),
            ("anchored", &[4, 7, 14]),
        ] {
            if domain == "dsc" && v[12].is_empty() {
                continue;
            }
            if domain == "anchored"
                && (v[14].is_empty() || !mask.contains(&v[13].parse::<usize>()?))
            {
                continue;
            }
            solutes.entry(domain).or_default().insert(s[0].to_string());
            for &j in cols {
                let val = v[j].parse::<f64>()?;
                let label = format!("{}_{}", domain, &r_headers()[j]);
                *invalid.entry(label.clone()).or_default() += usize::from(val >= 0.);
                out.entry(label)
                    .or_default()
                    .entry(key.into())
                    .or_default()
                    .push(((val - obs).abs(), (baseline - obs).abs()));
            }
        }
    }
    let mut results = Map::new();
    for (k, v) in out {
        results.insert(k, report(&v));
    }
    let mut count = 0;
    let mut hits = [0; 4];
    for p in panels.values().filter(|p| p.len() >= 3) {
        if p.iter().map(|x| &x.0).collect::<Set<_>>().len() != p.len() {
            continue;
        }
        count += 1;
        let best = |i: usize| {
            p.iter()
                .min_by(|a, b| b.1[i].total_cmp(&a.1[i]).then_with(|| a.0.cmp(&b.0)))
                .unwrap()
                .1[0]
        };
        for i in 1..=4 {
            hits[i - 1] += usize::from(best(0) == best(i));
        }
    }
    let n: Map<_, _> = solutes.into_iter().map(|(k, v)| (k, v.len())).collect();
    let output = serde_json::json!({"solutes":n,"panels":count,"top1_solvent":hits[0],"top1_ridge":hits[1],"top1_rf":hits[2],"top1_rf_baseline":hits[3],"invalid":invalid,"models":results});
    std::fs::write(
        "experiments/pure_solvents/strict.json",
        serde_json::to_string_pretty(&output)?,
    )?;
    Ok(())
}
fn r_headers() -> [&'static str; 15] {
    [
        "axis",
        "data_ordinal",
        "observed_logx",
        "global",
        "solvent",
        "molecule",
        "paired",
        "ridge_T",
        "neighbor",
        "closest_cos",
        "oov_share",
        "ideal",
        "corrected",
        "anchor_ordinal",
        "anchor_shift",
    ]
}
