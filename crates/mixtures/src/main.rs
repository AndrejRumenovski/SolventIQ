//! Frozen M1 comparison. See experiments/binary_mixtures/protocol.md.
use anyhow::{ensure, Context, Result};
use nalgebra::SMatrix;
use serde::Serialize;
use serde_json::json;
use solventiq_core::{fold, Components, MIX};
use solventiq_mixtures::*;
use solventiq_uncertainty::upper;
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs,
};
const OUT: &str = "experiments/binary_mixtures";
type Pair<'a> = (&'a str, &'a str);
#[derive(Clone, Copy)]
struct Row<'a> {
    n: usize,
    basis: Basis,
    solute: &'a str,
    doi: &'a str,
    group: &'a str,
    split: u64,
    pair: Pair<'a>,
    names: Pair<'a>,
    t: f64,
    frac: (f64, f64),
    x: f64,
    query: Option<Query<'a>>,
    peak: f64,
}
impl<'a> Row<'a> {
    fn sweep(&self) -> (&'a str, &'a str, Pair<'a>, Pair<'a>, u64, Basis) {
        (
            self.doi,
            self.solute,
            self.pair,
            self.names,
            self.t.to_bits(),
            self.basis,
        )
    }
}
fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    (v[(v.len() - 1) / 2] + v[v.len() / 2]) * 0.5
}
#[derive(Serialize)]
struct Metrics<'a> {
    basis: &'a str,
    task: &'a str,
    model: &'a str,
    train: usize,
    cal: usize,
    test: usize,
    cal_groups: usize,
    test_groups: usize,
    solutes: usize,
    papers: usize,
    systems: usize,
    sweeps: usize,
    mae: f64,
    rmse: f64,
    median_abs: f64,
    macro_mae: f64,
    worst_group_mae: f64,
    radius90: f64,
    row_coverage: f64,
    group_coverage: f64,
    invalid_x: usize,
    seen_pair_n: usize,
    seen_pair_mae: Option<f64>,
    unseen_pair_n: usize,
    unseen_pair_mae: Option<f64>,
    enhancements: Option<usize>,
    predicted_enhancements: Option<usize>,
    recovered_enhancements: Option<usize>,
}
fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}
fn score<'a>(
    rows: &[Row],
    seen: &Set<Pair>,
    basis: Basis,
    name: &'a str,
    conditional: bool,
    pred: impl Fn(&Row) -> Result<f64>,
) -> Result<Metrics<'a>> {
    let (mut train, mut cal) = (0, 0);
    let mut calmax: Map<&str, f64> = Map::new();
    let mut groups: Map<&str, Vec<f64>> = Map::new();
    let (mut systems, mut solutes, mut papers, mut sweeps) =
        (Set::new(), Set::new(), Set::new(), Set::new());
    let (mut abs, mut known, mut unknown) = (vec![], vec![], vec![]);
    let (mut events, mut tp, mut pos, mut invalid) = (0, 0, 0, 0);
    for r in rows.iter().filter(|r| !conditional || r.query.is_some()) {
        if r.split >= 2 {
            train += 1;
            continue;
        }
        let y = pred(r)?;
        ensure!(y.is_finite());
        let e = (y - r.x.log10()).abs();
        if r.split == 1 {
            cal += 1;
            let m = calmax.entry(r.group).or_default();
            *m = m.max(e);
            continue;
        }
        groups.entry(r.group).or_default().push(e);
        abs.push(e);
        systems.insert((r.solute, r.pair));
        solutes.insert(r.solute);
        papers.insert(r.doi);
        sweeps.insert(r.sweep());
        if seen.contains(&r.pair) {
            known.push(e);
        } else {
            unknown.push(e);
        }
        invalid += usize::from(y >= 0. || 10f64.powf(y) == 0.);
        if conditional {
            let actual = r.x.log10() > r.peak + 0.1;
            let forecast = y > r.peak + 0.1 && y < 0.;
            events += usize::from(actual);
            pos += usize::from(forecast);
            tp += usize::from(actual && forecast);
        }
    }
    ensure!(!abs.is_empty());
    let n = abs.len();
    let radius =
        upper(&calmax.values().copied().collect::<Vec<_>>(), 0.9).map_err(anyhow::Error::msg)?;
    let macros: Vec<_> = groups.values().map(|e| mean(e)).collect();
    Ok(Metrics {
        basis: basis.label(),
        task: if conditional {
            "two_endpoints_available"
        } else {
            "blind"
        },
        model: name,
        train,
        cal,
        test: n,
        cal_groups: calmax.len(),
        test_groups: groups.len(),
        solutes: solutes.len(),
        papers: papers.len(),
        systems: systems.len(),
        sweeps: sweeps.len(),
        mae: mean(&abs),
        rmse: (abs.iter().map(|e| e * e).sum::<f64>() / n as f64).sqrt(),
        median_abs: median(&mut abs),
        macro_mae: mean(&macros),
        worst_group_mae: macros.into_iter().reduce(f64::max).unwrap(),
        radius90: radius,
        row_coverage: abs.iter().filter(|e| **e <= radius).count() as f64 / n as f64,
        group_coverage: groups
            .values()
            .filter(|v| v.iter().all(|e| *e <= radius))
            .count() as f64
            / groups.len() as f64,
        invalid_x: invalid,
        seen_pair_n: known.len(),
        seen_pair_mae: (!known.is_empty()).then(|| mean(&known)),
        unseen_pair_n: unknown.len(),
        unseen_pair_mae: (!unknown.is_empty()).then(|| mean(&unknown)),
        enhancements: conditional.then_some(events),
        predicted_enhancements: conditional.then_some(pos),
        recovered_enhancements: conditional.then_some(tp),
    })
}
fn fit(rows: &[Row], basis: Basis, temperature: bool) -> Result<Model> {
    let mut gram = SMatrix::<f64, 8, 8>::identity();
    let mut rhs = Features::zeros();
    for r in rows.iter().filter(|r| r.split >= 2) {
        if let Some(q) = r.query {
            let f = q.features(temperature);
            gram += f * f.transpose();
            rhs += f * (r.x.log10() - q.log_blend());
        }
    }
    let beta = gram
        .cholesky()
        .context("singular ridge system")?
        .solve(&rhs);
    ensure!(beta.iter().all(|x| x.is_finite()));
    Ok(Model {
        basis,
        temperature,
        beta,
    })
}
fn main() -> Result<()> {
    let mask: Map<usize, u64> =
        csv::Reader::from_path("research/quality/admissible_benchmark_datasets/mixture.csv")?
            .deserialize()
            .collect::<csv::Result<_>>()?;
    let mut graph = Components::read_pure()?;
    let mut reader = csv::Reader::from_path(MIX)?;
    ensure!(
        reader.headers()?.get(17) == Some("Source")
            && reader.headers()?.get(2) == Some("Solubility(mole_fraction)")
    );
    let rec = reader.records().collect::<csv::Result<Vec<_>>>()?;
    let dois = rec
        .iter()
        .map(|r| r[17].trim().to_lowercase())
        .collect::<Vec<_>>();
    for (r, d) in rec.iter().zip(&dois) {
        graph.add(&r[0], d);
    }
    let mut anchors = Map::new();
    let mut checks = Set::new();
    let mut raw = vec![];
    let mut sols = Map::new();
    let mut pubs = Map::new();
    let mut all_ep = 0;
    for (i, (r, doi)) in rec.iter().zip(&dois).enumerate() {
        let n = i + 1;
        let (t, x): (f64, f64) = (r[1].parse()?, r[2].parse()?);
        ensure!(x > 0. && x < 1. && t.is_finite() && t > 0.);
        let (mut a, mut b) = (&r[8], &r[9]);
        let (mut u, mut v) = (&r[6], &r[7]);
        let (mut f, mut g): (f64, f64) = (r[10].parse()?, r[11].parse()?);
        normalize(f, g)?;
        if a > b {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut u, &mut v);
            std::mem::swap(&mut f, &mut g);
        }
        let group = graph.key(&r[0]);
        let split = fold(group).min(2);
        ensure!(
            pubs.insert(doi, split).is_none_or(|s| s == split)
                && sols.insert(&r[0], split).is_none_or(|s| s == split)
        );
        let row = Row {
            n,
            basis: Basis::parse(&r[12])?,
            solute: &r[0],
            doi,
            group,
            split,
            pair: (a, b),
            names: (u, v),
            t,
            frac: (f, g),
            x,
            query: None,
            peak: 0.,
        };
        let ep = f == 0. || g == 0.;
        ensure!(if ep {
            &r[18] == "True"
        } else {
            &r[18] == "False"
        });
        if ep {
            all_ep += 1;
            ensure!(!mask.contains_key(&n));
            let present = if f == 1. { a } else { b };
            let value = anchors
                .entry((row.solute, row.doi, t.to_bits(), present))
                .or_insert(Some(x));
            if *value != Some(x) {
                *value = None;
            }
            checks.insert((row.sweep(), present));
        } else if let Some(&bucket) = mask.get(&n) {
            ensure!(bucket == fold(group) && a != "-" && b != "-" && a != b);
            raw.push(row);
        }
    }
    ensure!(raw.len() == mask.len());
    let (mut incomplete, mut ambiguous, mut swaps) = (0, 0, 0);
    for r in &mut raw {
        let (a, b) = r.pair;
        if !checks.contains(&(r.sweep(), a)) || !checks.contains(&(r.sweep(), b)) {
            incomplete += 1;
            continue;
        }
        let lookup = |s| anchors[&(r.solute, r.doi, r.t.to_bits(), s)];
        let (Some(x), Some(y)) = (lookup(a), lookup(b)) else {
            ambiguous += 1;
            continue;
        };
        let first = Component {
            id: a,
            fraction: r.frac.0,
            x,
        };
        let second = Component {
            id: b,
            fraction: r.frac.1,
            x: y,
        };
        let q = Query::new(r.basis, r.t, first, second)?;
        let inv = Query::new(r.basis, r.t, second, first)?;
        ensure!(
            q.log_blend() == inv.log_blend()
                && q.linear_x() == inv.linear_x()
                && q.features(true) == inv.features(true)
                && q.features(false) == inv.features(false)
        );
        swaps += 1;
        r.query = Some(q);
        r.peak = x.max(y).log10();
    }
    let mut metrics = vec![];
    let mut params = vec![];
    let mut pred = csv::Writer::from_path(format!("{OUT}/conditional_test.csv"))?;
    pred.write_record([
        "ordinal",
        "basis",
        "log10_x_obs",
        "log_blend",
        "residual_log10_x",
    ])?;
    for basis in [Basis::Mass, Basis::Mole] {
        let rows = raw
            .iter()
            .filter(|r| r.basis == basis)
            .copied()
            .collect::<Vec<_>>();
        let mut groups: Map<_, Vec<_>> = Map::new();
        let mut all = vec![];
        for r in rows.iter().filter(|r| r.split == 2) {
            groups.entry(r.pair).or_default().push(r.x.log10());
            all.push(r.x.log10());
        }
        let med = median(&mut all);
        let pairs = groups
            .into_iter()
            .map(|(p, mut v)| (p, median(&mut v)))
            .collect::<Map<_, _>>();
        let pair_median = |r: &Row| Ok(*pairs.get(&r.pair).unwrap_or(&med));
        let seen = pairs.keys().copied().collect::<Set<_>>();
        metrics.push(score(&rows, &seen, basis, "global_median", false, |_| {
            Ok(med)
        })?);
        metrics.push(score(
            &rows,
            &seen,
            basis,
            "pair_median",
            false,
            pair_median,
        )?);
        metrics.push(score(
            &rows,
            &seen,
            basis,
            "matched_blind_pair",
            true,
            pair_median,
        )?);
        metrics.push(score(&rows, &seen, basis, "linear_x", true, |r| {
            Ok(r.query.unwrap().linear_x())
        })?);
        metrics.push(score(&rows, &seen, basis, "linear_log", true, |r| {
            Ok(r.query.unwrap().log_blend())
        })?);
        let support = rows
            .iter()
            .filter(|r| r.split == 2 && r.query.is_some())
            .map(|r| r.pair)
            .collect::<Set<_>>();
        for (temp, model) in [(false, "residual_no_t"), (true, "residual_t")] {
            let m = fit(&rows, basis, temp)?;
            metrics.push(score(&rows, &support, basis, model, true, |r| {
                m.raw_log(&r.query.unwrap())
            })?);
            params.push(
                json!({"basis":basis.label(),"model":model,"coefficients":m.beta.as_slice()}),
            );
            if temp {
                for r in rows.iter().filter(|r| r.split == 0 && r.query.is_some()) {
                    let q = r.query.unwrap();
                    pred.serialize((
                        r.n,
                        basis.label(),
                        r.x.log10(),
                        q.log_blend(),
                        m.raw_log(&q)?,
                    ))?;
                }
            }
        }
    }
    pred.flush()?;
    let mut out = csv::Writer::from_path(format!("{OUT}/mixture_prediction_benchmarks.csv"))?;
    for m in &metrics {
        out.serialize(m)?;
    }
    out.flush()?;
    let qa = json!({"input":rec.len(),"endpoints":all_ep,"endpoint_groups":anchors.len(),"conflicting_endpoint_groups":anchors.values().filter(|v|v.is_none()).count(),"admitted":raw.len(),"incomplete":incomplete,"ambiguous":ambiguous,"symmetry_checked":swaps,"solutes_disjoint":sols.len(),"dois_disjoint":pubs.len()});
    println!("{qa}");
    fs::write(
        format!("{OUT}/mixture_symmetry_tests/checks.json"),
        serde_json::to_string_pretty(&qa)?,
    )?;
    fs::write(
        format!("{OUT}/models.json"),
        serde_json::to_string_pretty(&params)?,
    )?;
    Ok(())
}
