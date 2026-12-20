use super::*;
use solventiq_mixtures::{normalize, Basis, Component, Query};
type Key = (usize, usize, usize, usize, u64, Basis, String, String);
#[derive(Clone)]
struct Sweep {
    key: Key,
    ends: [bool; 2],
    inside: Vec<(usize, f64, f64)>,
}
#[derive(Clone)]
struct Obs {
    n: usize,
    sweep: usize,
    doc: usize,
    mass: bool,
    s: usize,
    g: usize,
    f: u8,
    z: f64,
    y: f64,
    a: f64,
    b: f64,
    l: f64,
    x: Vec<f64>,
    u: Vec<f64>,
    extra: Vec<f64>,
    molar_ratio: f64,
}
fn shape(z: f64) -> f64 {
    4. * z * (1. - z)
}
fn adapt(y: f64, l: f64, z: f64, z0: f64) -> f64 {
    l + shape(z) / shape(z0) * y
}
fn load_mix(db: &Data) -> Result<Vec<Obs>> {
    let allowed = mask("mixture")?;
    let mut sweeps = Map::<Key, Sweep>::new();
    let mut ends = Map::new();
    for (i, r) in rows(MIX)?.iter().enumerate() {
        let s = db.ids[&r[0]];
        let f = db.parts[s].1;
        if f != 1 && f != db.test && !db.train(f) {
            continue;
        }
        let doc = db.docs[&norm(&r[17])];
        let t = r[1].parse::<f64>()?.to_bits();
        let y = r[2].parse::<f64>()?.log10();
        ensure!(physical(y));
        let (mut a, mut b) = (db.ids[&r[8]], db.ids[&r[9]]);
        let (mut u, mut v) = (r[6].to_string(), r[7].to_string());
        let (mut z, mut h) = normalize(r[10].parse()?, r[11].parse()?)?;
        if a > b {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut u, &mut v);
            std::mem::swap(&mut z, &mut h);
        }
        let key = (s, doc, a, b, t, Basis::parse(&r[12])?, u, v);
        let q = sweeps.entry(key.clone()).or_insert_with(|| Sweep {
            key,
            ends: [false; 2],
            inside: vec![],
        });
        if z == 1. || h == 1. {
            q.ends[usize::from(h == 1.)] = true;
            let k = (s, doc, t, if z == 1. { a } else { b });
            let x = ends.entry(k).or_insert(Some(y));
            if *x != Some(y) {
                *x = None;
            }
        } else if allowed.contains(&(i + 1)) {
            q.inside.push((i + 1, z, y));
        }
    }
    let mut obs = vec![];
    for (id, q) in sweeps.into_values().enumerate() {
        if q.ends != [true, true] || q.inside.is_empty() {
            continue;
        }
        let (s, d, i, j, t, basis, _, _) = q.key;
        let (Some(a), Some(b)) = (ends[&(s, d, t, i)], ends[&(s, d, t, j)]) else {
            continue;
        };
        let (g, f) = db.parts[s];
        let t = f64::from_bits(t);
        let mut zs = Set::new();
        if !q
            .inside
            .iter()
            .all(|r| zs.insert((r.1 * 1e10).round() as i64))
        {
            continue;
        }
        let (Some(u), Some(v), Some(r)) = (&db.mol[i].fp, &db.mol[j].fp, &db.mol[s].fp) else {
            continue;
        };
        for (n, z, y) in q.inside {
            let left = Component {
                id: &db.mol[i].raw,
                fraction: z,
                x: 10f64.powf(a),
            };
            let right = Component {
                id: &db.mol[j].raw,
                fraction: 1. - z,
                x: 10f64.powf(b),
            };
            let item = Query::new(basis, t, left, right)?;
            let x = item.features(true).as_slice().to_vec();
            ensure!(Query::new(basis, t, right, left)?.features(true) == item.features(true));
            let mut extra = vec![
                z,
                1. - z,
                t,
                a,
                b,
                (a - b).abs(),
                a.max(b),
                u.tanimoto(v),
                r.tanimoto(u),
                r.tanimoto(v),
            ];
            let mut rk = x.clone();
            for k in 0..8 {
                let (p, h, l) = (u.descriptors[k], v.descriptors[k], r.descriptors[k]);
                extra.extend([
                    p,
                    h,
                    l,
                    (p - h).abs(),
                    (l - p).abs(),
                    (l - h).abs(),
                    z * p + (1. - z) * h,
                ]);
                let scale = [100., 10., 2., 2., 50., 2., 3., 1.][k];
                let dq = (p - h) / scale;
                let w = shape(z) * 298.15 / t;
                rk.extend([
                    w * dq.abs(),
                    w * dq * (2. * z - 1.),
                    w * dq * dq,
                    w * dq * dq * (2. * z - 1.).powi(2),
                    w * l / scale * dq.abs(),
                ]);
            }
            let ratio = if basis == Basis::Mass {
                u.descriptors[0] / v.descriptors[0]
            } else {
                1.
            };
            obs.push(Obs {
                n,
                sweep: id,
                doc: d,
                mass: basis == Basis::Mass,
                s,
                g,
                f,
                z,
                y,
                a,
                b,
                l: item.log_blend(),
                x,
                u: rk,
                extra,
                molar_ratio: ratio,
            });
        }
    }
    Ok(obs)
}
fn report(
    _db: &Data,
    all: &[&Obs],
    raw: &[f64],
    scores: Option<&[f64]>,
    name: &str,
    log: &mut csv::Writer<fs::File>,
) -> Result<V> {
    let mut arms = vec![];
    let mut top = Map::<usize, Vec<(f64, f64, f64)>>::new();
    let (mut tp, mut fp, mut pos, mut total, mut invalid) = (0, 0, 0, 0, 0);
    let mut rec = vec![];
    let mut compounds = Set::new();
    let mut papers = Set::new();
    for (i, (&r, &p)) in all.iter().zip(raw).enumerate() {
        let cal = r.f == 1;
        let pred = p.min(-1e-10);
        arms.push(Point {
            id: r.n,
            g: r.g,
            cal,
            y: r.y,
            p: pred,
            scale: 0.15 + shape(r.z),
        });
        let actual = r.y > r.a.max(r.b) + 0.1;
        let flagged = scores.map_or(pred > r.a.max(r.b) + 0.1, |v| v[i] >= 0.5);
        log.serialize((name, r.n, r.sweep, r.g, cal, r.z, r.a, r.b, r.y, p, flagged))?;
        if cal {
            continue;
        }
        invalid += usize::from(!physical(p));
        total += 1;
        pos += usize::from(actual);
        tp += usize::from(actual && flagged);
        fp += usize::from(!actual && flagged);
        compounds.insert(r.s);
        papers.insert(r.doc);
        top.entry(r.sweep)
            .or_insert_with(|| vec![(0., r.b, r.b), (1., r.a, r.a)])
            .push((r.z, r.y, pred));
        let (init, fr) = if r.a >= r.b {
            (r.a, r.z)
        } else {
            (r.b, 1. - r.z)
        };
        let ratio = if r.a >= r.b {
            r.molar_ratio
        } else {
            1. / r.molar_ratio
        };
        let fr = fr / (fr + (1. - fr) * ratio);
        let recovery = |x: f64| {
            solventiq_crystallization::antisolvent(10f64.powf(init), 10f64.powf(x), 1., 1., fr)
                .unwrap()
                .recovery
        };
        rec.push((recovery(pred) - recovery(r.y)).abs());
    }
    let mut errors = vec![];
    let mut regret = vec![];
    let mut hits = 0;
    for v in top.values() {
        let oracle = v.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max);
        let best = v.iter().max_by(|x, y| x.2.total_cmp(&y.2)).unwrap();
        let d = v
            .iter()
            .filter(|x| x.1 == oracle)
            .map(|x| (x.0 - best.0).abs())
            .fold(1., f64::min);
        hits += usize::from(d == 0.);
        errors.push(d);
        regret.push(oracle - best.1);
    }
    Ok(
        json!({"regression":summary(&arms),"tp":tp,"fp":fp,"positive":pos,"recall":tp as f64/pos as f64,"precision":tp as f64/(tp+fp)as f64,"false_positive_rate":fp as f64/(total-pos)as f64,"invalid_before_bound":invalid,"solutes":compounds.len(),"papers":papers.len(),"sweeps":top.len(),"maxima_correct":hits,"composition_mae":mean(&errors),"grid_regret_logx":mean(&regret),"recovery_mae":mean(&rec)}),
    )
}
pub fn run(db: &Data) -> Result<()> {
    let obs = load_mix(db)?;
    let mut log = csv::Writer::from_path(format!("{}/mixtures.csv", db.raw))?;
    log.write_record([
        "method", "id", "sweep", "group", "cal", "z", "a", "b", "y", "p_raw", "event",
    ])?;
    let mut out = Map::new();
    for basis in ["mass", "mole"] {
        let a: Vec<_> = obs
            .iter()
            .filter(|r| r.mass == (basis == "mass") && db.train(r.f))
            .collect();
        let b: Vec<_> = obs
            .iter()
            .filter(|r| r.mass == (basis == "mass") && !db.train(r.f))
            .collect();
        let y: Vec<_> = a.iter().map(|r| r.y - r.l).collect();
        let beta = ridge(&a.iter().map(|r| r.x.clone()).collect::<Vec<_>>(), &y, 1.);
        let beta2 = ridge(&a.iter().map(|r| r.u.clone()).collect::<Vec<_>>(), &y, 5.);
        let mut arms = Map::<String, Vec<f64>>::new();
        for (k, which) in ["linear_log", "linear_x", "phase1", "rk"]
            .into_iter()
            .enumerate()
        {
            arms.insert(
                which.into(),
                b.iter()
                    .map(|r| match k {
                        0 => r.l,
                        1 => (r.z * 10f64.powf(r.a) + (1. - r.z) * 10f64.powf(r.b)).log10(),
                        2 => r.l + dot(&r.x, &beta),
                        _ => r.l + dot(&r.u, &beta2),
                    })
                    .collect(),
            );
        }
        let feats = |r: &[&Obs]| r.iter().map(|r| r.extra.clone()).collect::<Vec<_>>();
        let t = feats(&b);
        let rf = model::forest(
            &feats(&a),
            &a.iter()
                .map(|r| (r.y - r.l) / shape(r.z).max(0.2))
                .collect::<Vec<_>>(),
            &t,
            317,
        )?;
        let p = b
            .iter()
            .zip(rf)
            .map(|(r, v)| r.l + shape(r.z) * v)
            .collect::<Vec<_>>();
        arms.insert("forest".into(), p.clone());
        let mut train = a.clone();
        for _ in 0..5 {
            train.extend(a.iter().copied().filter(|r| r.y > r.a.max(r.b) + 0.1));
        }
        let score = model::forest(
            &feats(&train),
            &train
                .iter()
                .map(|r| (r.y > r.a.max(r.b) + 0.1) as u8 as f64)
                .collect::<Vec<_>>(),
            &t,
            391,
        )?;
        let mut anchors = Map::<usize, usize>::new();
        for (i, r) in b.iter().enumerate() {
            let j = anchors.entry(r.sweep).or_insert(i);
            if (r.z - 0.5).abs() < (b[*j].z - 0.5).abs() {
                *j = i
            }
        }
        for (k, y) in &arms {
            let name = format!("{basis}_{k}");
            out.insert(name.clone(), report(db, &b, y, None, &name, &mut log)?);
        }
        let name = format!("{basis}_detector");
        out.insert(
            name.clone(),
            report(db, &b, &p, Some(&score), &name, &mut log)?,
        );
        let indices: Vec<_> = (0..b.len())
            .filter(|i| *i != anchors[&b[*i].sweep])
            .collect();
        let v = indices.iter().map(|&i| b[i]).collect::<Vec<_>>();
        for k in ["blind", "constant_excess", "gp", "linear_segment", "rk_gp"] {
            let y: Vec<_> = indices
                .iter()
                .map(|&i| {
                    let r = b[i];
                    let j = anchors[&r.sweep];
                    let c = b[j];
                    match k {
                        "blind" => p[i],
                        "constant_excess" => adapt(c.y - c.l, r.l, r.z, c.z),
                        "linear_segment" => {
                            if r.z <= c.z {
                                r.b + r.z / c.z * (c.y - r.b)
                            } else {
                                r.a + (1. - r.z) / (1. - c.z) * (c.y - r.a)
                            }
                        }
                        _ => {
                            let base = if k == "gp" { &p } else { &arms["rk"] };
                            let w = (-0.5 * ((r.z - c.z) / 0.5).powi(2)).exp();
                            adapt((c.y - base[j]) * w, base[i], r.z, c.z)
                        }
                    }
                })
                .collect();
            let name = format!("{basis}_one_{k}");
            out.insert(name.clone(), report(db, &v, &y, None, &name, &mut log)?);
        }
    }
    save(&format!("{}/mixtures.json", db.out), out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundary() {
        assert_eq!(adapt(2., -1., 0., 0.5), -1.);
        assert_eq!(shape(1.), 0.);
        assert_eq!(shape(0.25), shape(0.75));
    }
}
