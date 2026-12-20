//! Exploratory P1b analysis. See transfer_stress.md.
use anyhow::{ensure, Result};
use serde_json::json;
use solventiq_cli::potential;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
struct Case {
    article: String,
    group: String,
    solvent: String,
    form: String,
    x: f64,
    hot: f64,
    mid: f64,
    pred: f64,
}
impl Case {
    fn val(&self, i: usize) -> f64 {
        potential([self.x, self.mid, self.pred][i], self.hot).unwrap()
    }
}
fn mean(x: &[f64]) -> Option<f64> {
    if x.is_empty() {
        None
    } else {
        Some(x.iter().sum::<f64>() / x.len() as f64)
    }
}
fn interval(mut v: Vec<f64>) -> [f64; 2] {
    v.sort_by(f64::total_cmp);
    [v[249], v[9749]]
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
    let mut cases = vec![];
    let mut panels: Map<_, Vec<usize>> = Map::new();
    let mut systems: Map<_, Vec<usize>> = Map::new();
    let mut eligible = 0;
    let mut tagged = vec![];
    let mut missing = vec![];
    for row in csv::Reader::from_path(format!("{out}/predictions.csv"))?.records() {
        let r = row?;
        if &r[5] != "test" {
            continue;
        }
        let x: f64 = r[9].parse()?;
        let y: f64 = r[12].parse()?;
        let e = (x.log10() - y).abs();
        if r[2].is_empty() {
            missing.push(e);
        } else {
            tagged.push(e);
        }
        let s = Case {
            article: r[0].to_owned(),
            group: r[4].to_owned(),
            solvent: r[3].to_owned(),
            form: r[2].to_owned(),
            x,
            hot: r[11].parse()?,
            mid: r[10].parse()?,
            pred: 10f64.powf(y),
        };
        panels
            .entry((
                s.article.clone(),
                r[1].to_owned(),
                s.form.clone(),
                r[6].to_owned(),
                r[8].to_owned(),
            ))
            .or_default()
            .push(cases.len());
        systems
            .entry((
                r[1].to_owned(),
                s.solvent.clone(),
                s.form.clone(),
                r[6].to_owned(),
            ))
            .or_default()
            .push(cases.len());
        cases.push(s);
    }
    let mut clusters: Map<String, [f64; 3]> = Map::new();
    let (mut wins, mut losses) = (0usize, 0usize);
    for panel in panels.values().filter(|p| p.len() >= 3) {
        if panel.iter().any(|i| cases[*i].pred >= 1.) {
            continue;
        }
        eligible += 1;
        let best = |idx| {
            *panel
                .iter()
                .min_by(|&&a, &&b| {
                    cases[b]
                        .val(idx)
                        .total_cmp(&cases[a].val(idx))
                        .then_with(|| cases[a].solvent.cmp(&cases[b].solvent))
                })
                .unwrap()
        };
        let (oracle, control, two) = (
            cases[best(0)].val(0),
            cases[best(1)].val(0),
            cases[best(2)].val(0),
        );
        let delta = i32::from(oracle == two) - i32::from(oracle == control);
        wins += usize::from(delta > 0);
        losses += usize::from(delta < 0);
        let z = clusters.entry(cases[panel[0]].group.clone()).or_default();
        z[0] += 1.;
        z[1] += f64::from(delta);
        z[2] += control - two;
    }
    ensure!(eligible > 0);
    let z = clusters.values().collect::<Vec<_>>();
    let mut seed = 20261220u64;
    let (mut hits, mut regret) = (vec![], vec![]);
    for _ in 0..10000 {
        let mut sum = [0.; 3];
        for _ in 0..z.len() {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let v = z[((seed as u128 * z.len() as u128) >> 64) as usize];
            for j in 0..3 {
                sum[j] += v[j];
            }
        }
        hits.push(sum[1] / sum[0]);
        regret.push(sum[2] / sum[0]);
    }
    let mut cross = vec![];
    for labelled in [false, true] {
        let mut e = vec![];
        let mut obs = vec![];
        let mut papers = Set::new();
        let mut comp = Set::new();
        for set in systems.values().filter(|s| s.len() > 1) {
            for &i in set {
                let x = &cases[i];
                if x.form.is_empty() == labelled {
                    continue;
                }
                for &j in set {
                    let y = &cases[j];
                    if x.article == y.article {
                        continue;
                    }
                    papers.insert(&x.article);
                    comp.insert(&x.group);
                    e.push((x.pred.log10() - y.x.log10()).abs());
                    obs.push((x.x.log10() - y.x.log10()).abs());
                }
            }
        }
        cross.push(json!({"labelled":labelled,"articles":papers.len(),"components":comp.len(),"directed_pairs":e.len(),"measured_cross_mae":mean(&obs),"two_point_cross_mae":mean(&e)}));
    }
    let summary = json!({"panels":eligible,"clusters":z.len(),"net_top1_wins":wins,"net_top1_losses":losses,"top1_two_minus_control_ci":interval(hits),"regret_two_minus_control_ci":interval(regret),"labelled_mae":mean(&tagged),"unlabelled_mae":mean(&missing),"cross_study":cross});
    std::fs::write(
        format!("{out}/stress.json"),
        serde_json::to_string_pretty(&summary)?,
    )?;
    println!("{summary:#}");
    Ok(())
}
