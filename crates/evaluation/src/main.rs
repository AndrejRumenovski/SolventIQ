//! Deterministic P2-A benchmark, never tuned on the reported rows.
//! See benchmarks/frozen_protocols/{pure,evaluation}.md.
use anyhow::{ensure, Result};
use serde::Serialize;
use solventiq_core::{fold, Components, PURE};
use solventiq_uncertainty::upper;
use std::collections::{BTreeMap as Map, HashSet as Set};
use std::fs::File;
type Writer = csv::Writer<File>;
const AXES: [&str; 10] = [
    "row",
    "solute",
    "solvent",
    "publication",
    "system",
    "scaffold",
    "joint",
    "temperature",
    "canonical_solute",
    "observation",
];
const MODELS: [&str; 4] = [
    "global_median",
    "solvent_median",
    "additive",
    "system_fallback_additive",
];
const ROLES: [&str; 3] = ["test", "calibration", "train"];
type Panel = (String, String, String, u64);
struct Row {
    key: [String; 10],
    form: String,
    t: f64,
    y: f64,
}
impl Row {
    fn role(&self, k: usize) -> usize {
        if k == 7 {
            return if self.t >= 318.15 {
                0
            } else if self.t >= 303.15 {
                1
            } else {
                2
            };
        }
        (fold(&self.key[k]) as usize).min(2)
    }
    fn group(&self, k: usize) -> &str {
        &self.key[if k == 7 { 4 } else { k }]
    }
    fn panel(&self) -> Panel {
        (
            self.key[3].clone(),
            self.key[1].clone(),
            self.form.clone(),
            self.t.to_bits(),
        )
    }
}
fn load() -> Result<Vec<Row>> {
    let mut refmap = Map::new();
    for rec in csv::Reader::from_path("benchmarks/frozen_protocols/scaffolds.csv")?.records() {
        let r = rec?;
        ensure!(refmap
            .insert(r[0].to_owned(), (r[1].to_owned(), r[2].to_owned()))
            .is_none());
    }
    let c = Components::read_pure()?;
    let mut rd = csv::Reader::from_path(PURE)?;
    for (i, h) in [
        (1, "Temperature_K"),
        (3, "SMILES_Solvent"),
        (4, "Solubility(mole_fraction)"),
        (13, "solid_form_label"),
    ] {
        ensure!(rd.headers()?.get(i) == Some(h));
    }
    let mut rows = vec![];
    for (idx, r) in rd.records().enumerate() {
        let r = r?;
        let (t, x): (f64, f64) = (r[1].parse()?, r[4].parse()?);
        if !(t > 0. && t.is_finite() && x > 0. && x < 1.) {
            continue;
        }
        let (s, v, d) = (
            r[0].to_string(),
            r[3].to_string(),
            r[12].trim().to_lowercase(),
        );
        ensure!(!s.is_empty() && !v.is_empty() && !d.is_empty());
        let (sc, canon) = refmap
            .get(&s)
            .ok_or_else(|| anyhow::anyhow!("missing scaffold"))?;
        let sys = format!("{s}\t{v}");
        let comp = c.key(&s).to_owned();
        let obs = format!("{sys}\t{t}\t{x}");
        rows.push(Row {
            key: [
                (idx + 1).to_string(),
                s,
                v,
                d,
                sys,
                sc.clone(),
                comp,
                t.to_string(),
                canon.clone(),
                obs,
            ],
            form: r[13].to_string(),
            t,
            y: x.log10(),
        });
    }
    Ok(rows)
}
fn median(mut v: Vec<f64>) -> f64 {
    v.sort_unstable_by(f64::total_cmp);
    let n = v.len();
    (v[(n - 1) / 2] + v[n / 2]) / 2.
}
fn medians<'a>(train: &[&'a Row], axis: usize, target: impl Fn(&Row) -> f64) -> Map<&'a str, f64> {
    let mut values = Map::<_, Vec<_>>::new();
    for r in train {
        values
            .entry(r.key[axis].as_str())
            .or_default()
            .push(target(r));
    }
    values.into_iter().map(|(k, v)| (k, median(v))).collect()
}
struct Model<'a> {
    global: f64,
    solv: Map<&'a str, f64>,
    adj: Map<&'a str, f64>,
    system: Map<&'a str, f64>,
}
impl<'a> Model<'a> {
    fn fit(train: &[&'a Row]) -> Self {
        let global = median(train.iter().map(|r| r.y).collect());
        let solv = medians(train, 2, |r| r.y);
        let adj = medians(train, 1, |r| r.y - solv[&*r.key[2]]);
        Self {
            global,
            solv,
            adj,
            system: medians(train, 4, |r| r.y),
        }
    }
    fn predict(&self, r: &Row) -> [f64; 4] {
        let s = *self.solv.get(&*r.key[2]).unwrap_or(&self.global);
        let a = s + self.adj.get(&*r.key[1]).unwrap_or(&0.);
        [
            self.global,
            s,
            a,
            *self.system.get(&*r.key[4]).unwrap_or(&a),
        ]
    }
}
fn audit(split: usize, roles: &[Vec<&Row>; 3], w: &mut Writer) -> Result<()> {
    for (i, axis) in AXES.iter().enumerate() {
        let groups = roles.each_ref().map(|v| {
            v.iter()
                .map(|r| r.key[i].as_str())
                .filter(|s| !s.is_empty())
                .collect::<Set<_>>()
        });
        for (a, b) in [(2, 1), (2, 0), (1, 0)] {
            let shared = groups[a].intersection(&groups[b]).count();
            if i == split || (split == 6 && [1, 3, 4].contains(&i)) {
                ensure!(shared == 0, "partition leak");
            }
            let n = roles[b]
                .iter()
                .filter(|x| groups[a].contains(x.key[i].as_str()))
                .count();
            w.serialize((
                AXES[split],
                axis,
                ROLES[a],
                ROLES[b],
                groups[a].len(),
                groups[b].len(),
                shared,
                n,
                roles[b].len(),
            ))?;
        }
    }
    Ok(())
}
#[derive(Serialize)]
struct Report {
    split: &'static str,
    model: &'static str,
    train: usize,
    cal: usize,
    test: usize,
    cal_groups: usize,
    test_groups: usize,
    mae: f64,
    rmse: f64,
    median_abs: f64,
    macro_mae: f64,
    worst_group_mae: f64,
    unphysical: usize,
    radius90: f64,
    row_coverage: f64,
    group_coverage: f64,
    panels: usize,
    duplicate_panels_rejected: usize,
    top1: Option<f64>,
    top3: Option<f64>,
    pairwise: Option<f64>,
    pairs: usize,
}
#[derive(Default)]
struct Ranking {
    valid: usize,
    dup: usize,
    top1: usize,
    top3: usize,
    pairs: usize,
    credit: f64,
}
impl Ranking {
    fn add(&mut self, mut panel: Vec<(&str, f64, f64)>) {
        if panel.len() < 3 {
            return;
        }
        if panel.iter().map(|x| x.0).collect::<Set<_>>().len() != panel.len() {
            self.dup += 1;
            return;
        }
        self.valid += 1;
        panel.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(b.0)));
        let best = panel.iter().map(|x| x.1).reduce(f64::max).unwrap();
        self.top1 += usize::from(panel[0].1 == best);
        self.top3 += usize::from(panel[..3].iter().any(|x| x.1 == best));
        for (i, a) in panel.iter().enumerate() {
            for b in &panel[i + 1..] {
                if a.1 == b.1 {
                    continue;
                }
                self.pairs += 1;
                self.credit += if a.2 == b.2 {
                    0.5
                } else if a.1 > b.1 {
                    1.
                } else {
                    0.
                };
            }
        }
    }
}
fn frac(n: f64, d: usize) -> Option<f64> {
    (d > 0).then(|| n / d as f64)
}
fn assess(
    k: usize,
    j: usize,
    roles: &[Vec<&Row>; 3],
    model: &Model,
    groups_out: &mut Writer,
) -> Result<Report> {
    let [test, cal, train] = roles;
    let mut scores = Map::<&str, f64>::new();
    for r in cal {
        let e = (r.y - model.predict(r)[j]).abs();
        let s = scores.entry(r.group(k)).or_default();
        *s = s.max(e);
    }
    let radius90 =
        upper(&scores.values().copied().collect::<Vec<_>>(), 0.9).map_err(anyhow::Error::msg)?;
    let mut groups = Map::<&str, Vec<f64>>::new();
    let mut panels = Map::<_, Vec<_>>::new();
    let mut unphysical = 0;
    let mut errors = vec![];
    for r in test {
        let p = model.predict(r)[j];
        ensure!(p.is_finite());
        let e = (r.y - p).abs();
        errors.push(e);
        groups.entry(r.group(k)).or_default().push(e);
        panels
            .entry(r.panel())
            .or_default()
            .push((r.key[2].as_str(), r.y, p));
        unphysical += usize::from(p >= 0.);
    }
    let mut rank = Ranking::default();
    for p in panels.into_values() {
        rank.add(p);
    }
    let mut macro_mae = 0.;
    let mut worst: f64 = 0.;
    let mut covered = 0;
    for (g, v) in &groups {
        let m = v.iter().sum::<f64>() / v.len() as f64;
        macro_mae += m;
        worst = worst.max(m);
        let ok = v.iter().all(|e| *e <= radius90);
        covered += usize::from(ok);
        if k != 0 {
            groups_out.serialize((AXES[k], MODELS[j], g, v.len(), m, ok))?;
        }
    }
    let n = errors.len() as f64;
    let ng = groups.len() as f64;
    Ok(Report {
        split: AXES[k],
        model: MODELS[j],
        train: train.len(),
        cal: cal.len(),
        test: test.len(),
        cal_groups: scores.len(),
        test_groups: groups.len(),
        mae: errors.iter().sum::<f64>() / n,
        rmse: (errors.iter().map(|x| x * x).sum::<f64>() / n).sqrt(),
        row_coverage: errors.iter().filter(|x| **x <= radius90).count() as f64 / n,
        group_coverage: covered as f64 / ng,
        median_abs: median(errors),
        macro_mae: macro_mae / ng,
        worst_group_mae: worst,
        unphysical,
        radius90,
        panels: rank.valid,
        duplicate_panels_rejected: rank.dup,
        top1: frac(rank.top1 as f64, rank.valid),
        top3: frac(rank.top3 as f64, rank.valid),
        pairwise: frac(rank.credit, rank.pairs),
        pairs: rank.pairs,
    })
}
fn main() -> Result<()> {
    let rows = load()?;
    let mut output = csv::Writer::from_path("benchmarks/evaluation_results.csv")?;
    let mut overlap = csv::Writer::from_path("benchmarks/overlap.csv")?;
    overlap.write_record([
        "split",
        "identity",
        "a",
        "b",
        "keys_a",
        "keys_b",
        "keys_shared",
        "rows_b_seen_in_a",
        "rows_b",
    ])?;
    let mut groups = csv::Writer::from_path("benchmarks/test_groups.csv")?;
    groups.write_record(["split", "model", "group", "rows", "mae", "all_covered"])?;
    let mut all = vec![];
    for k in 0..8 {
        let mut roles: [Vec<&Row>; 3] = Default::default();
        for row in &rows {
            if !row.key[k].is_empty() {
                roles[row.role(k)].push(row);
            }
        }
        ensure!(roles.iter().all(|x| !x.is_empty()));
        audit(k, &roles, &mut overlap)?;
        let m = Model::fit(&roles[2]);
        for j in 0..4 {
            let report = assess(k, j, &roles, &m, &mut groups)?;
            output.serialize(&report)?;
            all.push(report);
        }
    }
    groups.flush()?;
    overlap.flush()?;
    output.flush()?;
    std::fs::write(
        "benchmarks/evaluation_results.json",
        serde_json::to_string_pretty(&all)?,
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample(t: f64, s: &str, v: &str, y: f64) -> Row {
        let mut key: [String; 10] = Default::default();
        key[1] = s.into();
        key[2] = v.into();
        key[4] = format!("{s}\t{v}");
        Row {
            key,
            form: String::new(),
            t,
            y,
        }
    }
    #[test]
    fn bands() {
        assert_eq!(sample(303.15, "a", "b", -1.).role(7), 1);
        assert_eq!(sample(318.15, "a", "b", -1.).role(7), 0);
    }
    #[test]
    fn fallbacks() {
        let a = sample(300., "a", "v", -1.);
        let b = sample(299., "b", "v", -3.);
        let m = Model::fit(&[&a, &b]);
        assert_eq!(m.predict(&a), [-2., -2., -1., -1.]);
        assert_eq!(m.predict(&sample(299., "z", "w", -9.)), [-2.; 4]);
    }
    #[test]
    fn ties() {
        let mut a = Ranking::default();
        a.add(vec![("v", -1., -1.), ("z", -1., -1.), ("a", -2., -1.)]);
        assert_eq!((a.pairs, a.credit, a.top1, a.top3), (2, 1., 0, 1));
        a.add(vec![("a", 1., 1.); 3]);
        assert_eq!(a.dup, 1);
    }
}
