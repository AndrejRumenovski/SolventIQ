//! Execute P2-C from the workspace root with no Python or network services.
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use solventiq_chemistry::{features, Features};
use solventiq_core::{fold, Components, PURE};
use solventiq_ml::{inputs, median, DescriptorModel, Input, Residuals};
use solventiq_uncertainty::upper;
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs,
    time::Instant,
};
const OUT: &str = "research/ml";
struct Row {
    ordinal: usize,
    solute: usize,
    solvent: usize,
    group: usize,
    doi: String,
    x: Input,
    y: f64,
    part: u64,
}
fn id(s: &str, ids: &mut Map<String, Option<usize>>, dict: &mut Vec<Features>) -> Option<usize> {
    *ids.entry(s.to_owned()).or_insert_with(|| {
        let f = features(s).ok()?;
        let idx = dict.len();
        dict.push(f);
        Some(idx)
    })
}
fn load(joint: bool) -> Result<(Vec<Row>, Vec<Features>)> {
    let graph = Components::read_pure()?;
    let mut ids = Map::new();
    let mut dict = vec![];
    let mut rows = vec![];
    let mut groups = Map::new();
    for (index, rec) in csv::Reader::from_path(PURE)?.records().enumerate() {
        let r = rec?;
        let Some(a) = id(&r[0], &mut ids, &mut dict) else {
            continue;
        };
        let Some(b) = id(&r[3], &mut ids, &mut dict) else {
            continue;
        };
        let (t, x): (f64, f64) = (r[1].parse()?, r[4].parse()?);
        if !(t > 0. && t.is_finite() && x > 0. && x < 1.) {
            continue;
        }
        let g = if joint { graph.key(&r[0]) } else { &r[0] };
        let n = groups.len();
        let group = *groups.entry(g.to_owned()).or_insert(n);
        rows.push(Row {
            ordinal: index + 1,
            solute: a,
            solvent: b,
            doi: r[12].trim().to_lowercase(),
            group,
            x: inputs(&dict[a], &dict[b], t)?,
            y: x.log10(),
            part: fold(g),
        });
    }
    Ok((rows, dict))
}
fn avg(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}
#[derive(Serialize)]
struct Score<'a> {
    split: &'a str,
    model: &'a str,
    n: usize,
    groups: usize,
    mae: f64,
    rmse: f64,
    medae: f64,
    macro_mae: f64,
    worst_mae: f64,
    nonphysical: usize,
    cal_groups: usize,
    radius90: f64,
    coverage90: f64,
    low_similarity_n: usize,
    low_similarity_mae: Option<f64>,
    high_similarity_n: usize,
    high_similarity_mae: Option<f64>,
}
fn score<'a>(
    split: &'a str,
    model: &'a str,
    q: &[&Row],
    p: &[f64],
    similarity: &Map<usize, (f64, f64)>,
) -> Result<Score<'a>> {
    ensure!(q.len() == p.len() && p.iter().all(|v| v.is_finite()));
    let mut groups: Map<usize, Vec<f64>> = Map::new();
    let mut cal: Map<usize, f64> = Map::new();
    let mut err = vec![];
    let mut nonphysical = 0;
    let mut low = vec![];
    let mut high = vec![];
    for (r, y) in q.iter().zip(p) {
        let e = (r.y - y).abs();
        if r.part == 1 {
            let max = cal.entry(r.group).or_default();
            *max = max.max(e);
            continue;
        }
        if similarity[&r.solute].1 < 0.4 {
            low.push(e)
        } else {
            high.push(e)
        }
        err.push(e);
        groups.entry(r.group).or_default().push(e);
        nonphysical += usize::from(*y >= 0.);
    }
    let radius =
        upper(&cal.values().copied().collect::<Vec<_>>(), 0.9).map_err(anyhow::Error::msg)?;
    let coverage = groups
        .values()
        .filter(|g| g.iter().all(|e| *e <= radius))
        .count() as f64
        / groups.len() as f64;
    let ge: Vec<_> = groups.values().map(|g| avg(g)).collect();
    Ok(Score {
        split,
        model,
        n: err.len(),
        groups: groups.len(),
        mae: avg(&err),
        rmse: (err.iter().map(|e| e * e).sum::<f64>() / err.len() as f64).sqrt(),
        medae: median(err)?,
        macro_mae: avg(&ge),
        worst_mae: ge.into_iter().reduce(f64::max).unwrap(),
        nonphysical,
        cal_groups: cal.len(),
        radius90: radius,
        coverage90: coverage,
        low_similarity_n: low.len(),
        low_similarity_mae: (!low.is_empty()).then(|| avg(&low)),
        high_similarity_n: high.len(),
        high_similarity_mae: (!high.is_empty()).then(|| avg(&high)),
    })
}
fn save<T: Serialize + for<'a> Deserialize<'a>>(model: &T, split: &str, name: &str) -> Result<T> {
    let dir = "data/processed/ml";
    fs::create_dir_all(dir)?;
    let path = format!("{dir}/{split}_{name}.postcard");
    let data = postcard::to_allocvec(model).map_err(anyhow::Error::msg)?;
    fs::write(&path, &data)?;
    postcard::from_bytes(&fs::read(path)?).map_err(anyhow::Error::msg)
}
fn main() -> Result<()> {
    let mut results = csv::Writer::from_path(format!("{OUT}/model_comparison.csv"))?;
    let mut overlap = csv::Writer::from_path(format!("{OUT}/overlap.csv"))?;
    overlap.write_record([
        "split",
        "train",
        "calibration",
        "test",
        "excluded",
        "group_intersection",
        "solute_intersection",
        "doi_intersection",
        "cal_test_groups_shared",
        "cal_train_groups_shared",
    ])?;
    let mut timing = csv::Writer::from_path(format!("{OUT}/benchmark_models/timing.csv"))?;
    timing.write_record(["split", "model", "fit_ms", "prediction_ms", "predict_rows"])?;
    for split in ["joint", "solute"] {
        let (rows, dict) = load(split == "joint")?;
        let (train, q): (Vec<_>, Vec<_>) = rows.iter().partition(|r| r.part > 1);
        let test: Vec<_> = q.iter().copied().filter(|r| r.part == 0).collect();
        let cal: Vec<_> = q.iter().copied().filter(|r| r.part == 1).collect();
        let groups = |v: &[&Row]| v.iter().map(|r| r.group).collect::<Set<_>>();
        let solutes = |v: &[&Row]| v.iter().map(|r| r.solute).collect::<Set<_>>();
        let papers = |v: &[&Row]| v.iter().map(|r| r.doi.clone()).collect::<Set<_>>();
        let shared = groups(&train).intersection(&groups(&test)).count();
        let common = solutes(&train).intersection(&solutes(&test)).count();
        let doi = papers(&train).intersection(&papers(&test)).count();
        let ct = groups(&cal).intersection(&groups(&test)).count();
        let cr = groups(&cal).intersection(&groups(&train)).count();
        ensure!(shared + common + ct + cr == 0 && (split != "joint" || doi == 0));
        overlap.serialize((
            split,
            train.len(),
            cal.len(),
            test.len(),
            125752 - rows.len(),
            shared,
            common,
            doi,
            ct,
            cr,
        ))?;
        let y: Vec<_> = train.iter().map(|r| r.y).collect();
        let global = median(y.clone())?;
        let mut sv: Map<usize, Vec<f64>> = Map::new();
        for r in &train {
            sv.entry(r.solvent).or_default().push(r.y);
        }
        let med: Map<_, _> = sv
            .into_iter()
            .map(|(k, v)| Ok((k, median(v)?)))
            .collect::<Result<_>>()?;
        let base = |r: &Row| med.get(&r.solvent).copied().unwrap_or(global);
        let start = Instant::now();
        let mut by: Map<usize, Vec<f64>> = Map::new();
        for r in &train {
            by.entry(r.solute).or_default().push(r.y - base(r));
        }
        let gp = Residuals::fit(by, &dict)?;
        let fit = start.elapsed().as_secs_f64() * 1e3;
        let start = Instant::now();
        let sims: Map<_, _> = solutes(&q)
            .into_iter()
            .map(|s| (s, gp.predict(&dict[s])))
            .collect();
        let pred: Vec<_> = q.iter().map(|r| base(r) + sims[&r.solute].0).collect();
        timing.serialize((
            split,
            "kernel",
            fit,
            start.elapsed().as_secs_f64() * 1e3,
            q.len(),
        ))?;
        let loaded = save(&gp, split, "residual_kernel")?;
        let mut baselines = Map::new();
        let mut raw_solvents = Map::new();
        for r in &train {
            raw_solvents.insert(r.ordinal, r.solvent);
        }
        for (n, rec) in csv::Reader::from_path(PURE)?.records().enumerate() {
            let rec = rec?;
            if let Some(i) = raw_solvents.get(&(n + 1)) {
                baselines.insert(rec[3].to_owned(), med[i]);
            }
        }
        let table = (global, baselines);
        ensure!(save(&table, split, "medians")? == table);
        for (&s, &val) in &sims {
            ensure!(loaded.predict(&dict[s]) == val);
        }
        for (name, p) in [
            ("global", vec![global; q.len()]),
            ("solvent", q.iter().map(|r| base(r)).collect()),
            ("kernel", pred),
        ] {
            results.serialize(score(split, name, &q, &p, &sims)?)?;
        }
        results.flush()?;
        let x: Vec<_> = train.iter().map(|r| r.x).collect();
        let xq: Vec<_> = q.iter().map(|r| r.x).collect();
        let mut scores = vec![];
        for name in ["ols", "ridge", "tanh", "rf", "boost"] {
            let start = Instant::now();
            let model = DescriptorModel::fit(name, &x, &y)?;
            let fit = start.elapsed().as_secs_f64() * 1e3;
            let start = Instant::now();
            let pred = model.predict(&xq)?;
            timing.serialize((
                split,
                name,
                fit,
                start.elapsed().as_secs_f64() * 1e3,
                q.len(),
            ))?;
            let loaded = save(&model, split, name)?;
            ensure!(pred == loaded.predict(&xq)?);
            scores.push(pred.clone());
            results.serialize(score(split, name, &q, &pred, &sims)?)?;
            results.flush()?;
            eprintln!("{split} {name}: {fit:.1} ms");
        }
        let mut exported =
            csv::Writer::from_path(format!("data/processed/ml/{split}_predictions.csv"))?;
        exported.write_record([
            "ordinal",
            "part",
            "group",
            "max_train_tanimoto",
            "truth",
            "solvent",
            "kernel",
            "ols",
            "ridge",
            "tanh",
            "rf",
            "boost",
        ])?;
        for (j, r) in q.iter().enumerate() {
            let (adj, mx) = sims[&r.solute];
            exported.serialize((
                r.ordinal,
                r.part,
                r.group,
                mx,
                r.y,
                base(r),
                base(r) + adj,
                scores[0][j],
                scores[1][j],
                scores[2][j],
                scores[3][j],
                scores[4][j],
            ))?;
        }
        exported.flush()?;
    }
    results.flush()?;
    overlap.flush()?;
    timing.flush()?;
    Ok(())
}
