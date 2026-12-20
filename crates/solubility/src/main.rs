use anyhow::{ensure, Result};
use serde::Serialize;
use solventiq_core::{fold, Components, PURE};
use solventiq_solubility::*;
use solventiq_uncertainty::upper;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
const OUT: &str = "experiments/pure_solvents";
struct Row {
    idx: usize,
    s: String,
    v: String,
    d: String,
    f: String,
    t: f64,
    y: f64,
    p: Option<f64>,
}
fn rows() -> Result<Vec<Row>> {
    let mut eq = Set::new();
    for r in csv::Reader::from_path("data/raw/22648301/BigSolDBv2.2_methods.csv")?.records() {
        let r = r?;
        if &r[1] == "equilibrium" {
            eq.insert(r[0].trim().to_lowercase());
        }
    }
    let mut phys = Map::new();
    for r in csv::Reader::from_path("data/raw/22648301/BigSolDBv2.2_solid_forms.csv")?.records() {
        let r = r?;
        let k = (r[0].trim().to_lowercase(), r[2].to_owned(), r[3].to_owned());
        let x = if eq.contains(&k.0)
            && &r[7] == "xrd_before_after"
            && &r[8] == "none"
            && &r[11] == "DSC"
            && &r[14] == "DSC"
            && !r[10].is_empty()
            && !r[13].is_empty()
        {
            let tm = r[10].parse::<f64>()?;
            if r[12].is_empty() || r[12].parse::<f64>()? > tm {
                Some((tm, r[13].parse::<f64>()?))
            } else {
                None
            }
        } else {
            None
        };
        phys.entry(k).and_modify(|v| *v = None).or_insert(x);
    }
    let mut rows = vec![];
    let mut rdr = csv::Reader::from_path(PURE)?;
    ensure!(
        rdr.headers()?.get(4) == Some("Solubility(mole_fraction)")
            && rdr.headers()?.get(13) == Some("solid_form_label")
    );
    for (id, r) in rdr.records().enumerate() {
        let r = r?;
        let (s, v, d, f) = (
            r[0].to_string(),
            r[3].to_string(),
            r[12].trim().to_lowercase(),
            r[13].to_string(),
        );
        ensure!(s.is_ascii() && v.is_ascii());
        let t = r[1].parse::<f64>()?;
        let x = r[4].parse::<f64>()?;
        if !(t > 0. && t.is_finite() && x > 0. && x < 1.) {
            continue;
        }
        let p = phys
            .get(&(d.clone(), s.clone(), f.clone()))
            .copied()
            .flatten()
            .filter(|_| v != "-")
            .and_then(|(tm, h)| ideal(t, tm, h));
        rows.push(Row {
            idx: id + 1,
            s,
            v,
            d,
            f,
            t,
            y: x.log10(),
            p,
        });
    }
    Ok(rows)
}
#[derive(Default)]
struct Scorer<'a> {
    test: Map<&'a str, Vec<f64>>,
    cal: Map<&'a str, f64>,
    bad: usize,
}
#[derive(Serialize)]
struct Metrics<'a> {
    axis: &'a str,
    domain: &'a str,
    model: &'a str,
    n: usize,
    groups: usize,
    mae: f64,
    rmse: f64,
    medae: f64,
    macro_mae: f64,
    worst_mae: f64,
    unphysical: usize,
    cal_groups: usize,
    radius90: Option<f64>,
    coverage90: Option<f64>,
}
fn avg(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}
impl<'a> Scorer<'a> {
    fn add(&mut self, key: &'a str, cal: bool, y: f64, p: f64) {
        assert!(p.is_finite());
        let e = (y - p).abs();
        if cal {
            let a = self.cal.entry(key).or_default();
            *a = a.max(e);
        } else {
            self.test.entry(key).or_default().push(e);
            self.bad += usize::from(p >= 0.);
        }
    }
    fn metrics<'b>(&self, axis: &'b str, domain: &'b str, model: &'b str) -> Metrics<'b> {
        let mut e: Vec<f64> = self.test.values().flatten().copied().collect();
        let macro_e = self.test.values().map(|v| avg(v)).collect::<Vec<_>>();
        let radius90 = upper(&self.cal.values().copied().collect::<Vec<_>>(), 0.9).ok();
        let groups = macro_e.len();
        let coverage90 = radius90.map(|r| {
            self.test
                .values()
                .filter(|v| v.iter().all(|e| *e <= r))
                .count() as f64
                / groups as f64
        });
        Metrics {
            axis,
            domain,
            model,
            n: e.len(),
            groups,
            mae: avg(&e),
            rmse: (e.iter().map(|x| x * x).sum::<f64>() / e.len() as f64).sqrt(),
            medae: median(&mut e),
            macro_mae: avg(&macro_e),
            worst_mae: macro_e.into_iter().reduce(f64::max).unwrap(),
            unphysical: self.bad,
            cal_groups: self.cal.len(),
            radius90,
            coverage90,
        }
    }
}
fn write_csv<T: Serialize>(name: &str, rows: &[T]) -> Result<()> {
    let mut w = csv::Writer::from_path(format!("{OUT}/{name}.csv"))?;
    for r in rows {
        w.serialize(r)?;
    }
    w.flush()?;
    Ok(())
}
fn main() -> Result<()> {
    let rows = rows()?;
    let graph = Components::read_pure()?;
    let mut scores = vec![];
    let mut models = Map::new();
    let mut predictions = csv::Writer::from_path(format!("{OUT}/predictions.csv.part"))?;
    predictions.write_record([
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
    ])?;
    for axis in ["solute", "publication", "joint"] {
        let split: Vec<_> = rows
            .iter()
            .map(|r| {
                let key = match axis {
                    "solute" => r.s.as_str(),
                    "publication" => r.d.as_str(),
                    _ => graph.key(&r.s),
                };
                (key, fold(key))
            })
            .collect();
        let mut ss = Set::new();
        let mut vs = Set::new();
        let mut all = vec![];
        let mut pa = vec![];
        let mut vm: Map<&str, Vec<f64>> = Map::new();
        let mut pm: Map<&str, Vec<f64>> = Map::new();
        let mut sys: Map<&str, Map<&str, Vec<f64>>> = Map::new();
        let mut panels: Map<_, Vec<usize>> = Map::new();
        for (j, r) in rows.iter().enumerate() {
            if split[j].1 < 2 {
                if r.v != "-" {
                    panels
                        .entry((&r.d, &r.s, &r.f, r.t.to_bits(), split[j].1))
                        .or_default()
                        .push(j);
                }
                continue;
            }
            ss.insert(r.s.as_str());
            vs.insert(r.v.as_str());
            all.push(r.y);
            vm.entry(&r.v).or_default().push(r.y);
            sys.entry(&r.v)
                .or_default()
                .entry(&r.s)
                .or_default()
                .push(r.y);
            if let Some(p) = r.p {
                pa.push(r.y - p);
                pm.entry(&r.v).or_default().push(r.y - p);
            }
        }
        let mut anchors = Map::new();
        for panel in panels.values_mut() {
            panel.sort_by_key(|&j| &rows[j].v);
            if panel.len() < 2 || panel.windows(2).any(|w| rows[w[0]].v == rows[w[1]].v) {
                continue;
            }
            for &j in &panel[1..] {
                anchors.insert(j, panel[0]);
            }
        }
        let global = median(&mut all);
        let delta = median(&mut pa);
        fn med(map: Map<&str, Vec<f64>>) -> Map<&str, f64> {
            map.into_iter()
                .map(|(k, mut v)| (k, median(&mut v)))
                .collect::<Map<_, _>>()
        }
        let (vm, pm) = (med(vm), med(pm));
        let sys: Map<_, _> = sys.into_iter().map(|(k, m)| (k, med(m))).collect();
        let sv = vocabulary(&ss, 1);
        let d = sv.len() + 1;
        let vv = vocabulary(&vs, d);
        let p = d + vv.len();
        let mut sf = Map::new();
        let mut vf = Map::new();
        for r in &rows {
            sf.entry(r.s.as_str())
                .or_insert_with(|| features(&r.s, &sv));
            vf.entry(r.v.as_str())
                .or_insert_with(|| features(&r.v, &vv));
        }
        let featurize = |r: &Row| {
            let mut x = vec![(0, 1.)];
            x.extend(&sf[r.s.as_str()].0);
            x.extend(&vf[r.v.as_str()].0);
            x.push((p, (r.t - 298.15) / 25.));
            x
        };
        let mut stats = RidgeStats::new(p + 1);
        for (j, r) in rows.iter().enumerate() {
            if split[j].1 >= 2 {
                stats.update(&featurize(r), r.y);
            }
        }
        let (wm, wp, wt) = (stats.solve(d)?, stats.solve(p)?, stats.solve(p + 1)?);
        let mut cosine_cache = Map::new();
        let mut domains: Map<(&str, &str), Scorer> = Map::new();
        let mut training = vec![];
        let mut dropped = vec![];
        for (j, r) in rows.iter().enumerate() {
            let (key, b) = split[j];
            let x = featurize(r);
            let t = pred(&wt, &x);
            if b >= 2 {
                training.push((r.y - t).abs());
                continue;
            }
            let (s, v) = (r.s.as_str(), r.v.as_str());
            let sims = cosine_cache.entry(s).or_insert_with(|| {
                ss.iter()
                    .map(|&k| (k, cosine(&sf[s].0, &sf[k].0)))
                    .collect::<Map<_, _>>()
            });
            let top = sims.values().copied().reduce(f64::max).unwrap();
            let domain = if ss.contains(s) {
                "same_solute"
            } else if top < 0.7 {
                "sim_lt_70"
            } else if top < 0.9 {
                "sim_70_90"
            } else {
                "sim_ge_90"
            };
            let nn = sys
                .get(v)
                .map(|k| {
                    *k.iter()
                        .min_by(|(a, _), (b, _)| sims[*b].total_cmp(&sims[*a]))
                        .unwrap()
                        .1
                })
                .unwrap_or(global);
            let sol = vm.get(v).copied().unwrap_or(global);
            let (m, pair) = (pred(&wm, &x), pred(&wp, &x));
            let mut add = |domain, model, val| {
                domains
                    .entry((domain, model))
                    .or_default()
                    .add(key, b == 1, r.y, val)
            };
            for (model, z) in [
                ("global", global),
                ("solvent", sol),
                ("molecule", m),
                ("paired", pair),
                ("ridge_T", t),
                ("neighbor", nn),
            ] {
                add("all", model, z);
            }
            for (model, z) in [("solvent", sol), ("ridge_T", t)] {
                add(domain, model, z);
                if v != "-" {
                    add("solvent_token_resolved", model, z);
                }
            }
            let corr = r.p.map(|ideal| ideal + pm.get(v).copied().unwrap_or(delta));
            if let (Some(ideal), Some(c)) = (r.p, corr) {
                for (model, z) in [
                    ("solvent", sol),
                    ("ridge_T", t),
                    ("ideal", ideal),
                    ("ideal_residual", c),
                ] {
                    add("dsc", model, z);
                }
            }
            let anchor = anchors.get(&j).map(|&k| &rows[k]);
            let shift = anchor.map(|a| a.y + sol - vm.get(a.v.as_str()).copied().unwrap_or(global));
            if let Some(a) = shift {
                for (model, z) in [("solvent", sol), ("ridge_T", t), ("anchor_shift", a)] {
                    add("other_solvent", model, z);
                }
            }
            if b == 0 {
                dropped.push(sf[s].1);
                predictions.serialize((
                    axis,
                    r.idx,
                    r.y,
                    global,
                    sol,
                    m,
                    pair,
                    t,
                    nn,
                    top,
                    sf[s].1,
                    r.p,
                    corr,
                    anchor.map(|a| a.idx),
                    shift,
                ))?;
            }
        }
        for ((domain, model), a) in domains {
            if !a.test.is_empty() {
                scores.push(a.metrics(axis, domain, model));
            }
        }
        models.insert(axis,serde_json::json!({"train_n":all.len(),"dsc_train_n":pa.len(),"solutes":ss.len(),"solvents":vs.len(),"ridge_T_training_mae":avg(&training),"test_mean_solute_oov":avg(&dropped),"solute_vocab":sv,"solvent_vocab":vv,"molecule":wm,"paired":wp,"ridge_T":wt,"global_median":global,"solvent_medians":vm,"physical_global_residual":delta,"physical_solvent_residuals":pm}));
    }
    predictions.flush()?;
    drop(predictions);
    std::fs::rename(
        format!("{OUT}/predictions.csv.part"),
        format!("{OUT}/predictions.csv"),
    )?;
    write_csv("pure_solvent_benchmarks", &scores)?;
    std::fs::write(
        format!("{OUT}/models.json"),
        serde_json::to_string(&models)?,
    )?;
    std::fs::write(
        format!("{OUT}/pure_solvent_benchmarks.json"),
        serde_json::to_string_pretty(&scores)?,
    )?;
    Ok(())
}
