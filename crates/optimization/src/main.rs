//! Compare historical choices only, with no site eligibility.
use anyhow::{ensure, Result};
use serde::Serialize;
use serde_json::Value;
use solventiq_optimization::*;
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs::File,
};
const BASE: &str = "research/optimization";
struct Row {
    ordinal: usize,
    solvent: String,
    metrics: [Objective; 4],
    component: String,
}
#[derive(Default, Serialize)]
struct Summary {
    method: String,
    floor: f64,
    panels: usize,
    components: usize,
    oracle_feasible: usize,
    selected: usize,
    valid_choice: usize,
    violations: usize,
    missed_by_abstention: usize,
    correct_abstention: usize,
    hit1: usize,
    hit3: usize,
    valid_given_choice: f64,
    valid_given_feasible: f64,
    hit1_given_feasible: f64,
    hit3_given_feasible: f64,
    median_charge_excess_fraction: Option<f64>,
    median_charge_factor_common: Option<f64>,
    common_valid: usize,
}
#[derive(Serialize)]
struct Detail {
    panel: usize,
    floor: f64,
    method: String,
    oracle_ordinal: Option<usize>,
    choice_ordinal: Option<usize>,
    actual_recovery: Option<f64>,
    actual_charge: Option<f64>,
    hit1: bool,
    hit3: bool,
    valid: bool,
}
fn med(x: &mut [f64]) -> Option<f64> {
    if x.is_empty() {
        return None;
    }
    x.sort_by(f64::total_cmp);
    Some((x[(x.len() - 1) / 2] + x[x.len() / 2]) * 0.5)
}
fn load() -> Result<Vec<Vec<Row>>> {
    let mut mw = Map::new();
    for r in csv::Reader::from_path("research/identity/molecule_validation_results.csv")?.records()
    {
        let r = r?;
        if &r[9] == "ok" {
            mw.insert(r[0].to_owned(), r[12].parse::<f64>()?);
        }
    }
    let mut reference = Map::new();
    for r in csv::Reader::from_path("research/crystallization/cooling.csv")?.records() {
        let r = r?;
        reference.insert(
            r[0].parse::<usize>()?,
            (
                r[1].parse::<f64>()?,
                if r[3].is_empty() {
                    None
                } else {
                    Some(r[3].parse::<f64>()?)
                },
            ),
        );
    }
    let radius = serde_json::from_reader::<_, Value>(File::open(
        "experiments/transfer/identified/results.json",
    )?)?["two_point"]["radius_90"]
        .as_f64()
        .unwrap();
    let mut m = Map::<_, Vec<Row>>::new();
    let mut tested = 0;
    for (i, row) in csv::Reader::from_path("experiments/transfer/identified/predictions.csv")?
        .records()
        .enumerate()
    {
        let r = row?;
        if &r[5] != "test" {
            continue;
        }
        let num = |j: usize| r[j].parse::<f64>();
        let (hot, two, ms, mu) = (num(11)?, num(12)?, mw[&r[3]], mw[&r[1]]);
        let eval = |x| Objective::new(hot, x, ms, mu);
        let metrics = [
            eval(num(9)?)?,
            eval(num(10)?)?,
            eval(10f64.powf(two))?,
            Objective::conservative(hot, two, radius, ms, mu)?,
        ];
        let (rec, q) = reference[&(i + 1)];
        ensure!(metrics[0].charge() == q && (metrics[0].recovery() - rec).abs() < 1e-12);
        tested += 1;
        let key = (
            r[0].to_owned(),
            r[1].to_owned(),
            r[2].to_owned(),
            num(6)?.to_bits(),
            num(8)?.to_bits(),
        );
        m.entry(key).or_default().push(Row {
            ordinal: i + 1,
            solvent: r[3].to_owned(),
            metrics,
            component: r[4].to_owned(),
        });
    }
    ensure!(tested == reference.len());
    let panels = m.into_values().filter(|p| p.len() >= 3).collect::<Vec<_>>();
    ensure!(panels.len() == 411);
    for p in &panels {
        ensure!(p.iter().map(|x| &x.solvent).collect::<Set<_>>().len() == p.len());
    }
    Ok(panels)
}
fn points(p: &[Row], j: usize) -> Vec<(&str, Objective)> {
    p.iter()
        .map(|r| (r.solvent.as_str(), r.metrics[j]))
        .collect()
}
fn main() -> Result<()> {
    use Criterion::*;
    let panels = load()?;
    let ncomp = panels
        .iter()
        .map(|p| &p[0].component)
        .collect::<Set<_>>()
        .len();
    let methods = [
        ("middle", 1, MinimumCharge),
        ("two_point", 2, MinimumCharge),
        ("bound", 3, MinimumCharge),
        ("max_recovery", 2, MaximumRecovery),
        ("hot_only", 2, HotOnly),
    ];
    let mut pareto = csv::Writer::from_path(format!("{BASE}/pareto.csv"))?;
    pareto.write_record([
        "method",
        "panels",
        "actual_frontier_members",
        "predicted_frontier_members",
        "intersection",
        "precision",
        "recall",
    ])?;
    for (method, j, _) in &methods[..3] {
        let (mut n, mut m, mut shared) = (0, 0, 0);
        for p in &panels {
            let truth = historical_pareto(&points(p, 0));
            let pred = historical_pareto(&points(p, *j));
            n += truth.len();
            m += pred.len();
            shared += truth.iter().filter(|k| pred.contains(k)).count();
        }
        pareto.serialize((
            method,
            panels.len(),
            n,
            m,
            shared,
            shared as f64 / m as f64,
            shared as f64 / n as f64,
        ))?;
    }
    pareto.flush()?;
    let mut detail = csv::Writer::from_path(format!(
        "{BASE}/retrospective_screening_experiments/decisions.csv"
    ))?;
    let mut summary = csv::Writer::from_path(format!("{BASE}/solvent_ranking_benchmarks.csv"))?;
    let mut results = Vec::new();
    for floor in [0.50, 0.75, 0.90] {
        for &(name, j, criterion) in &methods {
            let mut s = Summary {
                floor,
                method: name.into(),
                panels: panels.len(),
                components: ncomp,
                ..Default::default()
            };
            let (mut excess, mut common) = (vec![], vec![]);
            for (a, p) in panels.iter().enumerate() {
                let truth = points(p, 0);
                let oracle = rank(&truth, floor, MinimumCharge, Domain::HistoricalOnly)?
                    .first()
                    .copied();
                let ordered = rank(&points(p, j), floor, criterion, Domain::HistoricalOnly)?;
                let best = ordered.first().copied();
                let feasible = |i: usize| truth[i].1.recovery() >= floor;
                let hit = |i: usize| {
                    feasible(i)
                        && oracle.is_some_and(|o| truth[o].1.charge() == truth[i].1.charge())
                };
                let ok = best.is_some_and(feasible);
                let h1 = best.is_some_and(hit);
                let h3 = ordered.iter().take(3).any(|&i| hit(i));
                s.oracle_feasible += usize::from(oracle.is_some());
                s.selected += usize::from(best.is_some());
                s.valid_choice += usize::from(ok);
                s.violations += usize::from(best.is_some() && !ok);
                s.missed_by_abstention += usize::from(oracle.is_some() && best.is_none());
                s.correct_abstention += usize::from(oracle.is_none() && best.is_none());
                s.hit1 += usize::from(h1);
                s.hit3 += usize::from(h3);
                if ok {
                    let factor = truth[best.unwrap()].1.charge().unwrap()
                        / truth[oracle.unwrap()].1.charge().unwrap();
                    ensure!(factor >= 1. && factor.is_finite());
                    excess.push(factor - 1.);
                    let mut all = true;
                    for &(_, k, c) in &methods {
                        if !rank(&points(p, k), floor, c, Domain::HistoricalOnly)?
                            .first()
                            .is_some_and(|&i| feasible(i))
                        {
                            all = false;
                            break;
                        }
                    }
                    if all {
                        common.push(factor);
                    }
                }
                detail.serialize(Detail {
                    panel: a + 1,
                    floor,
                    method: name.into(),
                    oracle_ordinal: oracle.map(|i| p[i].ordinal),
                    choice_ordinal: best.map(|i| p[i].ordinal),
                    actual_recovery: best.map(|i| truth[i].1.recovery()),
                    actual_charge: best.and_then(|i| truth[i].1.charge()),
                    hit1: h1,
                    hit3: h3,
                    valid: ok,
                })?;
            }
            ensure!(s.oracle_feasible > 0 && s.selected > 0);
            s.valid_given_choice = s.valid_choice as f64 / s.selected as f64;
            s.valid_given_feasible = s.valid_choice as f64 / s.oracle_feasible as f64;
            s.hit1_given_feasible = s.hit1 as f64 / s.oracle_feasible as f64;
            s.hit3_given_feasible = s.hit3 as f64 / s.oracle_feasible as f64;
            s.median_charge_excess_fraction = med(&mut excess);
            s.common_valid = common.len();
            s.median_charge_factor_common = med(&mut common);
            ensure!(
                s.panels == s.selected + s.missed_by_abstention + s.correct_abstention
                    && s.selected == s.valid_choice + s.violations
                    && s.hit1 <= s.valid_choice
                    && s.hit3 >= s.hit1
                    && s.hit3 <= s.oracle_feasible
            );
            summary.serialize(&s)?;
            results.push(s);
        }
    }
    summary.flush()?;
    detail.flush()?;
    std::fs::write(
        format!("{BASE}/results.json"),
        serde_json::to_string_pretty(&results)?,
    )?;
    Ok(())
}
