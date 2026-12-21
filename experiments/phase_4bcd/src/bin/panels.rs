use anyhow::{ensure, Result};
use solventiq_review::condition::{Member, Panel};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
const TRACE: &str = "data/processed/phase_4bcd";
const BASE: &str = "data/processed/phase_2/final";
const OUT: &str = "benchmarks/phase_4bcd";
struct Prediction {
    id: usize,
    g: usize,
    cal: bool,
    novel: bool,
    y: f64,
    p: [f64; 7],
    sd: f64,
}
fn main() -> Result<()> {
    let mut features = Map::new();
    let mut obs = Map::new();
    for (i, r) in csv::Reader::from_path(solventiq_core::PURE)?
        .records()
        .enumerate()
    {
        let r = r?;
        if !features.contains_key(&r[3]) {
            features.insert(r[3].to_owned(), solventiq_chemistry::features(&r[3]).ok());
        }
        obs.insert(
            i + 1,
            (
                r[3].to_owned(),
                r[4].parse::<f64>()?.log10(),
                [&r[0], &r[1], &r[12], &r[13]].join("/"),
            ),
        );
    }
    let mut base = Map::new();
    for r in csv::Reader::from_path(format!("{BASE}/blind.csv"))?.records() {
        let r = r?;
        if &r[0] == "blend" {
            base.insert(r[1].parse::<usize>()?, r[5].parse::<f64>()?);
        }
    }
    let mut groups = Map::<(usize, usize), Vec<_>>::new();
    for r in csv::Reader::from_path("data/processed/phase_3/panels.csv")?.records() {
        let r = r?;
        if &r[0] == "3" && &r[3] == "gp" {
            groups
                .entry((r[2].parse()?, r[1].parse()?))
                .or_default()
                .push(r);
        }
    }
    let mut log = csv::Writer::from_path(format!("{TRACE}/conditional.csv"))?;
    log.write_record(
        "panel,k,group,cal,id,truth,gp,nearest,local,half,offset,affine,weighted,sd,novel"
            .split(','),
    )?;
    let mut scores = Map::new();
    let mut fixed = Set::new();
    for ((k, id), v) in groups {
        ensure!(v.len() == 3);
        if k == 10 {
            fixed.insert(id);
        }
        let mut ids = v
            .iter()
            .map(|r| r[6].parse::<usize>())
            .collect::<Result<Vec<_>, _>>()?;
        for r in v[0][7].split('|').filter(|s| !s.is_empty()) {
            ids.push(r.parse()?);
        }
        ensure!(ids.len() == k + 3 && ids.iter().all(|i| obs[i].2 == obs[&id].2));
        let members = ids
            .iter()
            .map(|i| Member {
                solvent_id: &obs[i].0,
                solvent: features[&obs[i].0].as_ref().unwrap(),
                baseline_log10: base[i],
            })
            .collect::<Vec<_>>();
        let mut panel = Panel::new(&members, 3)?;
        for (j, i) in ids.iter().enumerate().skip(3) {
            panel.observe(j, obs[i].1)?;
        }
        let mut out = vec![];
        for (j, r) in v.iter().enumerate() {
            let a = panel.estimate(j)?;
            let item = Prediction {
                id: ids[j],
                g: r[4].parse()?,
                cal: r[5].parse()?,
                novel: r[12].parse()?,
                y: obs[&ids[j]].1,
                p: [
                    a.gp,
                    a.nearest,
                    a.local,
                    (a.gp + a.nearest) / 2.,
                    a.offset,
                    a.affine,
                    a.weighted,
                ],
                sd: a.sd,
            };
            ensure!(
                (item.y - r[8].parse::<f64>()?).abs() < 1e-12
                    && (item.p[0] - r[9].parse::<f64>()?).abs() < 1e-11
                    && item.p.iter().all(|x| x.is_finite())
            );
            log.serialize((
                id, k, item.g, item.cal, item.id, item.y, item.p, item.sd, item.novel,
            ))?;
            out.push(item);
        }
        scores.insert((k, id), out);
    }
    log.flush()?;
    let mut table = csv::Writer::from_path(format!("{OUT}/conditional.csv"))?;
    table.write_record("scope,k,method,panels,groups,mae,rmse,worst_mae,hit,top2,regret,covered,width,invalid,missed_near,missed_far,unique_hits_vs_gp,lost_hits_vs_gp".split(','))?;
    for k in [0, 1, 2, 3, 5, 10] {
        for (j, name) in [
            "gp", "nearest", "local", "half", "offset", "affine", "weighted",
        ]
        .iter()
        .enumerate()
        {
            let mut cal = Map::<usize, f64>::new();
            let err = |x: &Prediction| (x.p[j].min(-1e-10) - x.y).abs();
            for (&(n, _), v) in &scores {
                if n == k && v[0].cal {
                    for x in v {
                        let e = cal.entry(x.g).or_default();
                        *e = e.max(err(x) / x.sd);
                    }
                }
            }
            let q = solventiq_uncertainty::upper(&cal.values().copied().collect::<Vec<_>>(), 0.9)
                .map_err(anyhow::Error::msg)?;
            for scope in ["available", "fixed", "novel"] {
                let mut g = Map::<usize, (f64, usize, bool)>::new();
                let mut s = [0.; 12];
                let mut count = 0.;
                for (&(n, id), v) in &scores {
                    if k != n
                        || v[0].cal
                        || scope == "fixed" && !fixed.contains(&id)
                        || scope == "novel" && !v[0].novel
                    {
                        continue;
                    }
                    ensure!(!cal.contains_key(&v[0].g));
                    let mut truth = v.iter().map(|x| x.y).collect::<Vec<_>>();
                    truth.sort_by(f64::total_cmp);
                    let order = |m: usize| {
                        let mut o = [0, 1, 2];
                        o.sort_by(|&a, &b| v[b].p[m].min(-1e-10).total_cmp(&v[a].p[m].min(-1e-10)));
                        o
                    };
                    let o = order(j);
                    let hit = v[o[0]].y == truth[2];
                    let gp = v[order(0)[0]].y == truth[2];
                    let near = truth[2] - truth[1] <= 0.1;
                    for x in v {
                        let a = g.entry(x.g).or_default();
                        a.0 += err(x);
                        a.1 += 1;
                        a.2 |= err(x) > q * x.sd;
                        s[0] += err(x);
                        s[1] += err(x).powi(2);
                        s[5] += 2. * q * x.sd;
                        s[6] += f64::from(x.p[j] >= 0.);
                    }
                    s[2] += f64::from(hit);
                    s[3] += f64::from(hit || v[o[1]].y == truth[2]);
                    s[4] += truth[2] - v[o[0]].y;
                    s[7] += f64::from(!hit && near);
                    s[8] += f64::from(!hit && !near);
                    s[9] += f64::from(hit && !gp);
                    s[10] += f64::from(!hit && gp);
                    count += 1.;
                }
                let worst = g.values().map(|a| a.0 / a.1 as f64).fold(0., f64::max);
                let covered = g.values().filter(|a| !a.2).count();
                let n = count * 3.;
                table.serialize((
                    scope,
                    k,
                    name,
                    count,
                    g.len(),
                    [
                        s[0] / n,
                        (s[1] / n).sqrt(),
                        worst,
                        s[2] / count,
                        s[3] / count,
                        s[4] / count,
                        covered as f64 / g.len() as f64,
                        s[5] / n,
                        s[6],
                        s[7],
                        s[8],
                        s[9],
                        s[10],
                    ],
                ))?;
            }
        }
    }
    table.flush()?;
    Ok(())
}
