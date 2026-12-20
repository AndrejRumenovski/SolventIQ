//! P1. See benchmarks/frozen_protocols/transfer.md.
use anyhow::{ensure, Result};
use rayon::prelude::*;
use serde_json::{json, Value};
use solventiq_cli::{potential, predict};
use solventiq_core::{fold, Components, PURE};
use solventiq_uncertainty::upper;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
type Key = (String, String, String, String);
type Series = Vec<(f64, f64)>;
type Panel = (String, String, String, u64, u64);
struct Case {
    key: Key,
    component: String,
    test: bool,
    c: (f64, f64),
    m: (f64, f64),
    h: (f64, f64),
    y: [f64; 2],
}
impl Case {
    fn error(&self, i: usize) -> f64 {
        (self.y[i] - self.c.1.log10()).abs()
    }
    fn r(&self, i: usize) -> Option<f64> {
        potential(10f64.powf(self.y[i]), self.h.1)
    }
    fn truth(&self) -> f64 {
        potential(self.c.1, self.h.1).unwrap()
    }
    fn panel(&self) -> Panel {
        (
            self.key.0.clone(),
            self.key.1.clone(),
            self.key.2.clone(),
            self.c.0.to_bits(),
            self.h.0.to_bits(),
        )
    }
}
fn case((key, mut series): (Key, Series), g: &Components) -> Result<Option<Case>> {
    series.sort_by(|a, b| a.0.total_cmp(&b.0));
    series.dedup();
    if series.len() < 5 || series.windows(2).any(|w| w[0].0 == w[1].0) {
        return Ok(None);
    }
    let (c, h) = (series[0], *series.last().unwrap());
    if h.0 - c.0 < 20. {
        return Ok(None);
    }
    let midpoint = (c.0 + h.0) / 2.;
    let dist = |x: f64| (x - midpoint).abs();
    let m = *series
        .iter()
        .min_by(|a, b| dist(a.0).total_cmp(&dist(b.0)))
        .unwrap();
    if m.0 - c.0 < 5. || h.0 - m.0 < 5. {
        return Ok(None);
    }
    let component = g.key(&key.1).to_string();
    let test = fold(&component) >= 2;
    let y = [m.1.log10(), predict(c.0, m, h)?];
    Ok(Some(Case {
        key,
        component,
        test,
        c,
        m,
        h,
        y,
    }))
}
fn avg(a: &[f64]) -> f64 {
    a.iter().sum::<f64>() / a.len() as f64
}
fn score(v: &[Case], i: usize) -> Result<Value> {
    let mut cal: Map<&str, f64> = Map::new();
    let mut errors = vec![];
    let mut groups: Map<&str, Vec<f64>> = Map::new();
    let mut panels: Map<Panel, Vec<&Case>> = Map::new();
    let mut unphysical = 0;
    let mut r_errors = vec![];
    let mut forms = 0;
    let mut negative = 0;
    let mut solutes = Set::new();
    let mut pubs = Set::new();
    for row in v {
        let e = row.error(i);
        if !row.test {
            let a = cal.entry(&row.component).or_default();
            *a = a.max(e);
            continue;
        }
        solutes.insert(&row.key.1);
        pubs.insert(&row.key.0);
        forms += usize::from(!row.key.2.is_empty());
        negative += usize::from(row.truth() < 0.);
        if let Some(r) = row.r(i) {
            r_errors.push((r - row.truth()).abs());
        } else {
            unphysical += 1;
        }
        groups.entry(&row.component).or_default().push(e);
        errors.push(e);
        panels.entry(row.panel()).or_default().push(row);
    }
    let rad = upper(&cal.values().copied().collect::<Vec<_>>(), 0.9).map_err(anyhow::Error::msg)?;
    let macro_errors: Vec<_> = groups.values().map(|v| avg(v)).collect();
    let cov = groups
        .values()
        .filter(|g| g.iter().all(|x| *x <= rad))
        .count() as f64
        / groups.len() as f64;
    let mut hits = [0, 0];
    let mut attrition = 0;
    let mut regret = vec![];
    let mut random = vec![];
    let mut sizes = vec![];
    for p in panels.values_mut().filter(|p| p.len() >= 3) {
        if p.iter().any(|x| x.r(1).is_none() || x.r(0).is_none()) {
            attrition += 1;
            continue;
        }
        p.sort_by(|a, b| {
            b.r(i)
                .unwrap()
                .total_cmp(&a.r(i).unwrap())
                .then_with(|| a.key.3.cmp(&b.key.3))
        });
        let best = p.iter().map(|x| x.truth()).reduce(f64::max).unwrap();
        let rank = p.iter().position(|x| x.truth() == best).unwrap();
        hits[0] += usize::from(rank == 0);
        hits[1] += usize::from(rank < 3);
        sizes.push(p.len() as f64);
        random.push(p.iter().filter(|x| x.truth() == best).count() as f64 / p.len() as f64);
        regret.push(best - p[0].truth());
    }
    ensure!(!regret.is_empty() && !errors.is_empty());
    errors.sort_by(f64::total_cmp);
    let n = errors.len();
    Ok(
        json!({"calibration_components":cal.len(),"test_components":groups.len(),"test_solutes":solutes.len(),"test_articles":pubs.len(),"nonempty_form_label":forms,"test_series":n,"negative_observed_potential":negative,"invalid_prediction":unphysical,
 "mae_logx":avg(&errors),"median_absolute_logx":(errors[n/2]+errors[(n-1)/2])*0.5,"rmse_logx":(errors.iter().map(|e|e*e).sum::<f64>()/n as f64).sqrt(),"macro_mae_logx":avg(&macro_errors),"worst_component_mae":macro_errors.iter().copied().reduce(f64::max),"radius_90":rad,"component_coverage":cov,"row_coverage":errors.iter().filter(|e|**e<=rad).count() as f64/n as f64,"mae_potential":avg(&r_errors),"panels":regret.len(),"panels_excluded_invalid":attrition,"mean_solvents":avg(&sizes),"top1":hits[0] as f64/regret.len() as f64,"uniform_top1":avg(&random),"top3":hits[1] as f64/regret.len() as f64,"mean_regret":avg(&regret)}),
    )
}
fn main() -> Result<()> {
    let scope = std::env::args().nth(1).unwrap_or_else(|| "raw".into());
    ensure!(matches!(scope.as_str(), "raw" | "identified" | "labelled"));
    let out = if scope == "raw" {
        "experiments/transfer".to_string()
    } else {
        format!("experiments/transfer/{scope}")
    };
    std::fs::create_dir_all(&out)?;
    let graph = Components::read_pure()?;
    let mut eq = Set::new();
    for row in csv::Reader::from_path("data/raw/22648301/BigSolDBv2.2_methods.csv")?.records() {
        let r = row?;
        if &r[1] == "equilibrium" {
            eq.insert(r[0].trim().to_lowercase());
        }
    }
    let mut forms = Map::new();
    for row in csv::Reader::from_path("data/raw/22648301/BigSolDBv2.2_solid_forms.csv")?.records() {
        let r = row?;
        let k = (
            r[0].trim().to_lowercase(),
            r[2].to_string(),
            r[3].to_string(),
        );
        forms
            .entry(k)
            .and_modify(|x| *x = false)
            .or_insert(&r[7] == "xrd_before_after" && &r[8] == "none");
    }
    let mut series: Map<Key, Series> = Map::new();
    let mut rows = 0;
    let mut rd = csv::Reader::from_path(PURE)?;
    ensure!(rd.headers()?.get(4) == Some("Solubility(mole_fraction)"));
    for row in rd.records() {
        let r = row?;
        let k = (
            r[12].trim().to_lowercase(),
            r[0].to_owned(),
            r[13].to_owned(),
        );
        if !eq.contains(&k.0)
            || forms.get(&k) != Some(&true)
            || k.1.contains('.')
            || r[3].contains('.')
            || (scope != "raw" && &r[3] == "-")
            || (scope == "labelled" && k.2.trim().is_empty())
        {
            continue;
        }
        let (t, x): (f64, f64) = (r[1].parse()?, r[4].parse()?);
        if t > 0. && t.is_finite() && x > 0. && x < 1. {
            rows += 1;
            series
                .entry((k.0, k.1, k.2, r[3].to_owned()))
                .or_default()
                .push((t, x));
        }
    }
    let count = series.len();
    let v = series
        .into_iter()
        .collect::<Vec<_>>()
        .into_par_iter()
        .map(|s| case(s, &graph))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    let report = json!({"matched_rows":rows,"series_before_filters":count,"eligible_series":v.len(),"middle_only":score(&v,0)?,"two_point":score(&v,1)?});
    let mut w = csv::Writer::from_path(format!("{out}/predictions.csv"))?;
    w.write_record([
        "doi",
        "solute",
        "form",
        "solvent",
        "component",
        "partition",
        "cold_K",
        "middle_K",
        "hot_K",
        "observed_cold_x",
        "middle_x",
        "hot_x",
        "two_point_logx",
        "observed_potential",
    ])?;
    for s in v {
        let truth = s.truth();
        w.serialize((
            s.key.0,
            s.key.1,
            s.key.2,
            s.key.3,
            s.component,
            if s.test { "test" } else { "calibration" },
            s.c.0,
            s.m.0,
            s.h.0,
            s.c.1,
            s.m.1,
            s.h.1,
            s.y[1],
            truth,
        ))?;
    }
    w.flush()?;
    std::fs::write(
        format!("{out}/results.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    println!("{report:#}");
    Ok(())
}
