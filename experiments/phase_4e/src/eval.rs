use super::*;
use solventiq_review::condition::{Member, Panel};
pub fn ci(v: &[(usize, f64, f64)]) -> [f64; 3] {
    let mut m = Map::new();
    for &(g, x, n) in v {
        let a = m.entry(g).or_insert((0., 0.));
        a.0 += x;
        a.1 += n;
    }
    let vals = m.into_values().collect::<Vec<_>>();
    let mut seed = 7391u64;
    let mut a = vec![];
    for _ in 0..2000 {
        let (mut x, mut n) = (0., 0.);
        for _ in &vals {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let (y, k) = vals[((seed as u128 * vals.len() as u128) >> 64) as usize];
            x += y;
            n += k;
        }
        if n > 0. {
            a.push(x / n);
        }
    }
    a.sort_by(f64::total_cmp);
    assert!(!a.is_empty());
    [
        vals.iter().map(|v| v.0).sum::<f64>() / vals.iter().map(|v| v.1).sum::<f64>(),
        a[a.len() / 40],
        a[39 * a.len() / 40],
    ]
}
pub fn q90(m: &Map<usize, f64>) -> Result<f64> {
    solventiq_uncertainty::upper(&m.values().copied().collect::<Vec<_>>(), 0.9)
        .map_err(anyhow::Error::msg)
}
type Predictions = Map<String, Map<usize, (f64, f64)>>;
pub fn read() -> Result<Predictions> {
    let mut p = Predictions::new();
    for r in rows(&format!("{TRACE}/final.csv"))? {
        let z: f64 = r[5].parse()?;
        ensure!(p
            .entry(r[0].to_owned())
            .or_default()
            .insert(r[1].parse()?, (z.min(-1e-10), r[6].parse()?))
            .is_none());
    }
    for arm in ["blend", "extended"] {
        p.insert(
            arm.into(),
            final_preds(arm)?
                .into_iter()
                .map(|(i, y)| (i, (y, 0.)))
                .collect(),
        );
    }
    Ok(p)
}
pub fn run(d: &Data) -> Result<()> {
    let p = read()?;
    let mut old = Map::new();
    for r in rows(&format!("{RAW}/final/thermal.csv"))? {
        if &r[0] == "residual" {
            old.insert(r[1].parse::<usize>()?, r[5].parse::<f64>()?.min(-1e-10));
        }
    }
    let mut w = csv::Writer::from_path(format!("{OUT}/calibration.csv"))?;
    w.write_record("arm,paired_against,scope,cal_groups,groups,n,mae,macro_mae,worst,delta,lo,hi,coverage,mean_width,abstain,accepted_mae,rejected_mae".split(','))?;
    let mut strata = csv::Writer::from_path(format!("{OUT}/coverage.csv"))?;
    strata.write_record("arm,motif,n,groups,complete,mean_width".split(','))?;
    for (name, a) in &p {
        let base = match name.as_str() {
            "surface_plus" => "surface_control",
            "dsc_joint" | "dsc_residual" => "residual",
            _ => "extended",
        };
        for adaptive in [false, true] {
            let scale = |s: f64| if adaptive { 0.15 + s } else { 1. };
            let mut cal = Map::<usize, f64>::new();
            for r in d.pure.iter().filter(|r| r.fold == 1) {
                if let Some(&(z, sd)) = a.get(&r.n) {
                    let m = cal.entry(r.group).or_default();
                    *m = m.max((r.y - z).abs() / scale(sd));
                }
            }
            let q = q90(&cal)?;
            let mut g = Map::new();
            let mut delta = vec![];
            let (mut yes, mut no, mut width) = (vec![], vec![], vec![]);
            let mut by = Map::<_, (Vec<f64>, Map<usize, bool>)>::new();
            for r in d.pure.iter().filter(|r| r.fold == 0) {
                if let Some(&(z, s)) = a.get(&r.n) {
                    ensure!(!cal.contains_key(&r.group));
                    let e = (r.y - z).abs();
                    let radius = q * scale(s);
                    width.push(radius * 2.);
                    let b = if base == "residual" {
                        old[&r.n]
                    } else {
                        p[base][&r.n].0
                    };
                    delta.push((r.group, e - (r.y - b).abs(), 1.));
                    let m = g.entry(r.group).or_insert((vec![], true));
                    m.0.push(e);
                    m.1 &= e <= radius;
                    if radius <= 0.3 {
                        yes.push(e)
                    } else {
                        no.push(e)
                    };
                    let f = by.entry(family(&d.mol[r.s].raw)).or_default();
                    f.0.push(radius * 2.);
                    *f.1.entry(r.group).or_insert(true) &= e <= radius;
                }
            }
            if adaptive {
                for (f, (v, h)) in by {
                    strata.serialize((
                        name,
                        f,
                        v.len(),
                        h.len(),
                        h.values().filter(|&&x| x).count(),
                        avg(&v),
                    ))?;
                }
            }
            let mac = g.values().map(|m| avg(&m.0)).collect::<Vec<_>>();
            let n = width.len() as f64;
            w.serialize((
                name,
                base,
                if adaptive { "scaled" } else { "constant" },
                cal.len(),
                g.len(),
                width.len(),
                (yes.iter().sum::<f64>() + no.iter().sum::<f64>()) / n,
                avg(&mac),
                mac.iter().copied().fold(0., f64::max),
                ci(&delta),
                g.values().filter(|m| m.1).count() as f64 / g.len() as f64,
                avg(&width),
                no.len() as f64 / n,
                (!yes.is_empty()).then(|| avg(&yes)),
                (!no.is_empty()).then(|| avg(&no)),
            ))?;
        }
    }
    panel(d, &p)?;
    external(d, &p)
}
fn ranks(y: &[f64], z: &[f64]) -> [f64; 9] {
    let mut order = (0..y.len()).collect::<Vec<_>>();
    order.sort_by(|&i, &j| z[j].total_cmp(&z[i]));
    let best = y.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mut f = [0.; 9];
    for (k, n) in [1, 2, 3, 5].iter().enumerate() {
        f[k] = f64::from(order.iter().take(*n).any(|&i| y[i] == best));
    }
    f[4] = best - y[order[0]];
    let mut truth = order.clone();
    truth.sort_by(|&i, &j| y[j].total_cmp(&y[i]));
    let mut sum = 0.;
    for (i, &a) in order.iter().enumerate() {
        sum += (i as f64 - truth.iter().position(|&b| a == b).unwrap() as f64).powi(2);
        for &b in &order[i + 1..] {
            if y[a] != y[b] {
                let good = if z[a] == z[b] {
                    0.5
                } else {
                    f64::from(y[a] > y[b])
                };
                f[5] += good;
                f[6] += 1.;
                if (y[a] - y[b]).abs() <= 0.1 {
                    f[7] += good;
                    f[8] += 1.;
                }
            }
        }
    }
    let n = y.len() as f64;
    f[5] /= f[6].max(1.);
    f[6] = 1. - 6. * sum / (n * (n * n - 1.));
    f
}
#[derive(Clone)]
struct Score {
    g: usize,
    cal: bool,
    fixed: bool,
    e: f64,
    sq: f64,
    scaled: f64,
    sd: f64,
    r: [f64; 9],
}
fn panel(d: &Data, p: &Predictions) -> Result<()> {
    let mut inputs = Map::<(usize, usize, usize), Vec<_>>::new();
    for r in csv::Reader::from_path("data/processed/phase_3/panels.csv")?.records() {
        let r = r?;
        if &r[3] == "gp" {
            inputs
                .entry((r[0].parse()?, r[2].parse()?, r[1].parse()?))
                .or_default()
                .push(r);
        }
    }
    let db = d.pure.iter().map(|r| (r.n, r)).collect::<Map<_, _>>();
    let mut out = Map::<_, Map<usize, Score>>::new();
    let mut log = csv::Writer::from_path(format!("{TRACE}/shots.csv"))?;
    log.write_record("q,k,panel,model,id,group,cal,y,p,sd".split(','))?;
    for (&(q, k, id), rows) in &inputs {
        let mut ids = rows
            .iter()
            .map(|r| r[6].parse::<usize>())
            .collect::<Result<Vec<_>, _>>()?;
        for r in rows[0][7].split('|').filter(|s| !s.is_empty()) {
            ids.push(r.parse()?);
        }
        ensure!(q + k == ids.len() && ids.iter().collect::<Set<_>>().len() == q + k);
        let a = db[&id];
        let y = ids[..q].iter().map(|i| db[i].y).collect::<Vec<_>>();
        ensure!(ids.iter().all(|i| db[i].panel == a.panel && db[i].t == a.t));
        for arm in ["blend", "plain", "contrast", "rank", "extended"] {
            let members = ids
                .iter()
                .map(|i| Member {
                    solvent_id: &d.mol[db[i].b].raw,
                    solvent: d.feat(db[i].b),
                    baseline_log10: p[arm][i].0,
                })
                .collect::<Vec<_>>();
            let mut gp = Panel::new(&members, q)?;
            for (j, i) in ids.iter().enumerate().skip(q) {
                gp.observe(j, db[i].y)?;
            }
            let guesses = (0..q).map(|j| gp.estimate(j)).collect::<Result<Vec<_>>>()?;
            for method in ["gp", "adaptive", "half"] {
                let mut s = Score {
                    g: a.group,
                    cal: a.fold == 1,
                    fixed: inputs.contains_key(&(q, 10, id)),
                    e: 0.,
                    sq: 0.,
                    scaled: 0.,
                    sd: 0.,
                    r: [0.; 9],
                };
                let mut z = vec![];
                let name = format!("{arm}_{method}");
                for (j, b) in guesses.iter().enumerate() {
                    if arm == "blend" {
                        ensure!((b.gp - rows[j][9].parse::<f64>()?).abs() < 1e-10);
                    }
                    let w = match method {
                        "gp" => 0.,
                        "half" => 0.5,
                        _ => {
                            members[q..]
                                .iter()
                                .map(|m| m.solvent.tanimoto(members[j].solvent))
                                .fold(0., f64::max)
                                * k as f64
                                / (k + 1) as f64
                        }
                    };
                    let v = (b.gp + w * (b.nearest - b.gp)).min(-1e-10);
                    z.push(v);
                    let e = (v - y[j]).abs();
                    s.e += e / q as f64;
                    s.sq += e * e / q as f64;
                    s.scaled = s.scaled.max(e / b.sd);
                    s.sd += b.sd / q as f64;
                    log.serialize((q, k, id, &name, ids[j], s.g, s.cal, y[j], v, b.sd))?;
                }
                s.r = ranks(&y, &z);
                out.entry((q, k, name)).or_default().insert(id, s);
            }
        }
    }
    let mut w = csv::Writer::from_path(format!("{OUT}/shots.csv"))?;
    w.write_record("queries,k,arm,scope,panels,groups,mae,rmse,hit,top2,top3,top5,regret,pair,spearman_order,near_pairs_correct,near_pairs,coverage,width,mae_delta_gp,lo,hi,hit_delta_gp,hit_lo,hit_hi".split(','))?;
    for ((q, k, name), scores) in &out {
        let mut cal = Map::<usize, f64>::new();
        for s in scores.values().filter(|s| s.cal) {
            let m = cal.entry(s.g).or_default();
            *m = m.max(s.scaled);
        }
        let u = q90(&cal)?;
        for fixed in [false, true] {
            let mut groups = Map::new();
            let (mut de, mut dh) = (vec![], vec![]);
            let mut z = [0.; 9];
            let (mut mae, mut sq, mut width) = (0., 0., 0.);
            for (id, s) in scores.iter().filter(|(_, s)| !s.cal && (!fixed || s.fixed)) {
                let b = &out[&(*q, *k, "blend_gp".into())][id];
                de.push((s.g, s.e - b.e, 1.));
                dh.push((s.g, s.r[0] - b.r[0], 1.));
                *groups.entry(s.g).or_insert(true) &= s.scaled <= u;
                mae += s.e;
                sq += s.sq;
                width += 2. * u * s.sd;
                for (x, y) in z.iter_mut().zip(s.r) {
                    *x += y;
                }
            }
            if de.is_empty() {
                continue;
            }
            let n = de.len() as f64;
            for x in &mut z[..7] {
                *x /= n;
            }
            w.serialize((
                q,
                k,
                name,
                if fixed { "fixed" } else { "available" },
                de.len(),
                groups.len(),
                mae / n,
                (sq / n).sqrt(),
                z,
                groups.values().filter(|&&x| x).count() as f64 / groups.len() as f64,
                width / n,
                ci(&de),
                ci(&dh),
            ))?;
        }
    }
    Ok(())
}
fn external(d: &Data, p: &Predictions) -> Result<()> {
    let keys = fs::read_to_string(format!("{TRACE}/v1keys.txt"))?;
    let keys = keys.lines().collect::<Set<_>>();
    let docs = rows("data/raw/phase_2/6984601/BigSolDB.csv")?
        .iter()
        .map(|r| norm(&r[5]))
        .collect::<Set<_>>();
    let fast = rows(&format!("{RAW}/final/fastsolv.csv"))?
        .iter()
        .map(|r| Ok((r[0].parse::<usize>()?, r[3].parse::<f64>()?)))
        .collect::<Result<Map<_, _>>>()?;
    let mut panels = Map::<usize, Vec<usize>>::new();
    for r in rows("data/processed/phase_4bcd/conditional.csv")? {
        if &r[1] == "0" && &r[3] == "false" {
            panels.entry(r[0].parse()?).or_default().push(r[4].parse()?);
        }
    }
    let db = d.pure.iter().map(|r| (r.n, r)).collect::<Map<_, _>>();
    let mut w = csv::Writer::from_path(format!("{OUT}/external.csv"))?;
    w.write_record("scope,arm,rows,groups,mae,rmse,macro,worst,invalid,mae_delta_fast,lo,hi,panels,panel_groups,hit,regret,hit_delta_fast,hit_lo,hit_hi".split(','))?;
    let src = rows(PURE)?;
    let mut ex = csv::Writer::from_path(format!("{OUT}/conditioned.csv"))?;
    ex.write_record(
        "scope,model,n_panels,groups,mae,hit,regret,mae_delta,lo,hi,hit_delta,hit_lo,hit_hi"
            .split(','),
    )?;
    let mut shot = Map::<usize, Vec<usize>>::new();
    for r in csv::Reader::from_path("data/processed/phase_3/panels.csv")?.records() {
        let r = r?;
        if &r[0] == "3" && &r[2] == "1" && &r[3] == "gp" && &r[5] == "false" {
            let a = shot.entry(r[1].parse()?).or_insert(vec![r[7].parse()?]);
            ensure!(a[0] == r[7].parse::<usize>()?);
            a.push(r[6].parse()?);
        }
    }
    for outside in [false, true] {
        let mask = fast
            .keys()
            .copied()
            .filter(|i| {
                !outside
                    || (!keys.contains(d.mol[db[i].s].block.as_str())
                        && !docs.contains(&norm(&src[i - 1][12])))
            })
            .collect::<Set<_>>();
        ensure!(mask.len() == if outside { 10111 } else { 21037 });
        let mut comp = Map::new();
        for name in ["fast", "extended", "plain", "contrast", "rank"] {
            let mut er = vec![];
            let mut hits = vec![];
            let mut regrets = vec![];
            let mut diff = vec![];
            let mut dh = vec![];
            for (id, ids) in shot
                .iter()
                .filter(|(_, x)| x.iter().all(|i| mask.contains(i)))
            {
                ensure!(ids.len() == 4);
                let members = ids[1..]
                    .iter()
                    .chain(&ids[..1])
                    .map(|i| Member {
                        solvent_id: &d.mol[db[i].b].raw,
                        solvent: d.feat(db[i].b),
                        baseline_log10: if name == "fast" {
                            fast[i].min(-1e-10)
                        } else {
                            p[name][i].0
                        },
                    })
                    .collect::<Vec<_>>();
                let mut model = Panel::new(&members, 3)?;
                model.observe(3, db[&ids[0]].y)?;
                let y = ids[1..].iter().map(|i| db[i].y).collect::<Vec<_>>();
                let z = (0..3)
                    .map(|i| Ok(model.estimate(i)?.gp.min(-1e-10)))
                    .collect::<Result<Vec<_>>>()?;
                let a = ranks(&y, &z);
                let e = y.iter().zip(z).map(|(u, v)| (u - v).abs()).sum::<f64>() / 3.;
                let g = db[id].group;
                if name == "fast" {
                    comp.insert(id, (e, a[0]));
                }
                diff.push((g, e - comp[id].0, 1.));
                dh.push((g, a[0] - comp[id].1, 1.));
                er.push(e);
                hits.push(a[0]);
                regrets.push(a[4]);
            }
            ex.serialize((
                if outside { "outside_v1" } else { "matched" },
                name,
                er.len(),
                diff.iter().map(|v| v.0).collect::<Set<_>>().len(),
                avg(&er),
                avg(&hits),
                avg(&regrets),
                ci(&diff),
                ci(&dh),
            ))?;
        }
        for name in [
            "fast",
            "alt_mapping",
            "extended",
            "plain",
            "contrast",
            "rank",
        ] {
            let z = |i: &usize| match name {
                "fast" => fast[i],
                "alt_mapping" => fast[i] - (1. + 10f64.powf(fast[i])).log10(),
                _ => p[name][i].0,
            };
            let mut errors = Map::<_, Vec<_>>::new();
            let mut delta = vec![];
            let mut hits = vec![];
            let mut v = vec![];
            let mut invalid = 0;
            for i in &mask {
                let a = db[i];
                let e = (a.y - z(i)).abs();
                v.push(e);
                errors.entry(a.group).or_default().push(e);
                delta.push((a.group, e - (a.y - fast[i]).abs(), 1.));
                invalid += usize::from(z(i) >= 0.);
            }
            let mac = errors.values().map(|v| avg(v)).collect::<Vec<_>>();
            let mut hit = vec![];
            let mut regret = vec![];
            for ids in panels
                .values()
                .filter(|ids| ids.iter().all(|i| mask.contains(i)))
            {
                let y = ids.iter().map(|i| db[i].y).collect::<Vec<_>>();
                let a = ranks(&y, &ids.iter().map(z).collect::<Vec<_>>());
                let b = ranks(&y, &ids.iter().map(|i| fast[i]).collect::<Vec<_>>());
                hit.push(a[0]);
                regret.push(a[4]);
                hits.push((db[&ids[0]].group, a[0] - b[0], 1.));
            }
            w.serialize((
                if outside { "outside_v1" } else { "matched" },
                name,
                v.len(),
                errors.len(),
                avg(&v),
                (v.iter().map(|x| x * x).sum::<f64>() / v.len() as f64).sqrt(),
                avg(&mac),
                mac.iter().copied().fold(0., f64::max),
                invalid,
                ci(&delta),
                hits.len(),
                hits.iter().map(|x| x.0).collect::<Set<_>>().len(),
                avg(&hit),
                avg(&regret),
                ci(&hits),
            ))?;
        }
    }
    Ok(())
}
