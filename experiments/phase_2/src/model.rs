use super::*;
pub fn steric(db: &Data) -> Result<Map<usize, [f64; 5]>> {
    let mut out = Map::new();
    for r in rows("research/phase_2/steric.csv")? {
        out.insert(
            db.ids[&r[0]],
            [
                r[2].parse()?,
                r[3].parse()?,
                r[4].parse()?,
                r[5].parse()?,
                r[6].parse()?,
            ],
        );
    }
    Ok(out)
}
use smartcore::{
    ensemble::random_forest_regressor::{
        RandomForestRegressor as RF, RandomForestRegressorParameters as Params,
    },
    linalg::basic::matrix::DenseMatrix,
};
pub fn forest(x: &[Vec<f64>], y: &[f64], t: &[Vec<f64>], seed: u64) -> Result<Vec<f64>> {
    let m = RF::fit(
        &DenseMatrix::from_2d_array(&x.iter().map(Vec::as_slice).collect::<Vec<_>>())?,
        &y.to_vec(),
        Params::default()
            .with_n_trees(36)
            .with_max_depth(15)
            .with_min_samples_leaf(5)
            .with_m(10.min(x[0].len()))
            .with_seed(seed),
    )?;
    Ok(m.predict(&DenseMatrix::from_2d_array(
        &t.iter().map(Vec::as_slice).collect::<Vec<_>>(),
    )?)?)
}
fn augmented(db: &Data, r: &Row) -> Vec<f64> {
    let a = db.feat(r.s);
    let b = db.feat(r.b);
    let mut v = inputs(a, b, r.t).unwrap().to_vec();
    let x = a.descriptors;
    let y = b.descriptors;
    v.extend([
        x[2] * y[3],
        x[3] * y[2],
        x[4] / x[0],
        y[4] / y[0],
        x[5] * y[5],
        x[6] / x[0],
        a.tanimoto(b),
    ]);
    for m in [r.s, r.b] {
        let s = &db.mol[m].raw;
        for tok in ["c", "N", "C(=O)", "O", "S", "F", "Cl", "#", "@"] {
            v.push(s.matches(tok).count() as f64);
        }
    }
    v
}
pub fn solvent(db: &Data) -> Result<(f64, Map<usize, f64>)> {
    let mut all = vec![];
    let mut d = Map::<_, Vec<_>>::new();
    for r in db.pure.iter().filter(|r| db.train(r.fold)) {
        all.push(r.y);
        d.entry(r.b).or_default().push(r.y);
    }
    Ok((
        median(all)?,
        d.into_iter()
            .map(|(k, v)| Ok((k, median(v)?)))
            .collect::<Result<_>>()?,
    ))
}
pub fn run(db: &Data) -> Result<()> {
    let train: Vec<_> = db.pure.iter().filter(|r| db.train(r.fold)).collect();
    let test: Vec<_> = db.pure.iter().filter(|r| !db.train(r.fold)).collect();
    let (global, med) = solvent(db)?;
    let base = |r: &Row| *med.get(&r.b).unwrap_or(&global);
    let known = train.iter().map(|r| r.s).collect::<Set<_>>();
    let scaffolds = known
        .iter()
        .map(|&s| &db.mol[s].scaffold)
        .collect::<Set<_>>();
    let sim: Map<_, _> = test
        .iter()
        .map(|r| r.s)
        .collect::<Set<_>>()
        .into_iter()
        .map(|s| {
            (
                s,
                known
                    .iter()
                    .map(|&a| db.feat(s).tanimoto(db.feat(a)))
                    .fold(0., f64::max),
            )
        })
        .collect();
    let mut data: Map<String, Vec<Point>> = Map::new();
    let pts = |v: Vec<f64>| {
        test.iter()
            .zip(v)
            .map(|(r, p)| Point::new(r, p, 1.35 - sim[&r.s]))
            .collect::<Vec<_>>()
    };
    data.insert("median".into(), pts(test.iter().map(|r| base(r)).collect()));
    let mut res = Map::<_, Vec<_>>::new();
    for r in &train {
        res.entry(r.s).or_default().push(r.y - base(r));
    }
    let dict = db
        .mol
        .iter()
        .map(|m| m.fp.clone().unwrap_or_else(|| db.feat(train[0].s).clone()))
        .collect::<Vec<_>>();
    let k = solventiq_ml::Residuals::fit(res, &dict)?;
    let correction: Map<_, _> = sim.keys().map(|&s| (s, k.predict(db.feat(s)).0)).collect();
    data.insert(
        "kernel".into(),
        pts(test.iter().map(|r| base(r) + correction[&r.s]).collect()),
    );
    let feat = |v: &[&Row]| {
        v.iter()
            .map(|r| inputs(db.feat(r.s), db.feat(r.b), r.t))
            .collect::<Result<Vec<_>>>()
    };
    let x = feat(&train)?;
    let t = feat(&test)?;
    let y = train.iter().map(|r| r.y).collect::<Vec<_>>();
    for (name, v) in ["rf", "boost", "ridge", "tanh"]
        .par_iter()
        .map(|&name| -> Result<_> {
            let timer = Instant::now();
            let m = DescriptorModel::fit(name, &x, &y)?;
            let train_time = timer.elapsed().as_secs_f64();
            let pred = m.predict(&t)?;
            eprintln!(
                "{name}: fit {train_time:.3}, predict {:.3}",
                timer.elapsed().as_secs_f64() - train_time
            );
            Ok((name, pts(pred)))
        })
        .collect::<Result<Vec<_>>>()?
    {
        data.insert(name.into(), v);
    }
    let aug = |v: &[&Row]| v.iter().map(|r| augmented(db, r)).collect::<Vec<_>>();
    data.insert(
        "extended".into(),
        pts(forest(&aug(&train), &y, &aug(&test), 192)?),
    );
    let graph = rows(&format!("{}/graph.csv", db.raw))?;
    for arm in ["product", "volume"] {
        let g = graph.iter().filter(|r| &r[0] == arm).collect::<Vec<_>>();
        ensure!(g.len() == test.len());
        let v = g
            .iter()
            .zip(&test)
            .map(|(r, q)| {
                assert_eq!(r[1].parse::<usize>().unwrap(), q.n);
                r[5].parse::<f64>().unwrap()
            })
            .collect();
        data.insert(arm.into(), pts(v));
    }
    // Upper physical bound. Retain diagnostics for invalid raw models. No clipping of scored baseline errors.
    let combined = test
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let a = ["rf", "boost", "extended", "product"].map(|k| data[k][i].p);
            mean(&a).min(-1e-10)
        })
        .collect();
    data.insert("blend".into(), pts(combined));
    dump(db, "blind", &data, "rf")?;
    let mut stats = Map::new();
    for kind in [
        "strict",
        "higher",
        "labelled",
        "unknown",
        "ambiguous",
        "scaffold_new",
        "solvent_new",
        "novel",
        "familiar",
        "accepted",
    ] {
        let keep = |r: &Row| match kind {
            "strict" => r.strict,
            "labelled" => r.label,
            "higher" => r.quality,
            "unknown" => !r.label,
            "ambiguous" => r.ambiguous,
            "scaffold_new" => !scaffolds.contains(&db.mol[r.s].scaffold),
            "solvent_new" => !med.contains_key(&r.b),
            "novel" => sim[&r.s] < 0.4,
            "familiar" => sim[&r.s] >= 0.4,
            _ => sim[&r.s] >= 0.4 && !r.ambiguous && r.quality,
        };
        let mut block = Map::new();
        for k in ["rf", "product", "blend", "extended", "median"] {
            let v = data[k]
                .iter()
                .zip(&test)
                .filter_map(|(p, r)| keep(r).then_some(*p))
                .collect::<Vec<_>>();
            block.insert(k, summary(&v));
        }
        stats.insert(kind, block);
    }
    save(&format!("{}/domains.json", db.out), stats)?;
    let geo = steric(db)?;
    for arm in ["thermal", "steric", "thermal_steric"] {
        let ok = |r: &&&Row| {
            if arm == "thermal_steric" {
                r.ideal.is_some() && geo.contains_key(&r.s) && geo.contains_key(&r.b)
            } else if arm == "thermal" {
                r.ideal.is_some()
            } else {
                geo.contains_key(&r.s) && geo.contains_key(&r.b)
            }
        };
        let a = train.iter().filter(ok).copied().collect::<Vec<_>>();
        let b = test.iter().filter(ok).copied().collect::<Vec<_>>();
        let mut results = Map::new();
        for name in if arm == "thermal_steric" {
            vec!["structure", "residual", "residual_volume"]
        } else if arm == "thermal" {
            vec![
                "structure",
                "thermal",
                "form",
                "residual",
                "residual_form",
                "ideal",
            ]
        } else {
            vec!["structure", "volume", "bits", "bits_volume"]
        } {
            let red = name.starts_with("residual");
            let encode = |v: &[&Row]| {
                v.iter()
                    .map(|r| {
                        let mut z = augmented(db, r);
                        if name.starts_with("bits") {
                            z.clear();
                            z.push(1000. / r.t);
                            for j in [r.s, r.b] {
                                let mut bits = [0u64; 2];
                                for (i, w) in db.feat(j).fingerprint.iter().enumerate() {
                                    bits[i % 2] |= w;
                                }
                                for w in bits {
                                    for i in 0..64 {
                                        z.push(((w >> i) & 1) as f64)
                                    }
                                }
                            }
                        }
                        if name.ends_with("volume") {
                            z.extend(geo[&r.s]);
                            z.extend(geo[&r.b]);
                        }
                        if name == "thermal" || red {
                            z.extend(r.thermal);
                            z.push(r.ideal.unwrap());
                        }
                        if name.ends_with("form") {
                            z.push(r.label as u8 as f64);
                            for i in 0..16 {
                                z.push((r.form == i) as u8 as f64);
                            }
                        }
                        z
                    })
                    .collect::<Vec<_>>()
            };
            let target = a
                .iter()
                .map(|r| r.y - if red { r.ideal.unwrap() } else { 0. })
                .collect::<Vec<_>>();
            let pred = if name == "ideal" {
                b.iter().map(|r| r.ideal.unwrap()).collect()
            } else {
                forest(&encode(&a), &target, &encode(&b), 1413)?
            };
            let points = b
                .iter()
                .zip(pred)
                .map(|(r, p)| Point::new(r, p + if red { r.ideal.unwrap() } else { 0. }, 1.))
                .collect();
            results.insert(name.to_string(), points);
        }
        if arm == "steric" {
            for name in ["product", "volume"] {
                results.insert(
                    format!("graph_{name}"),
                    data[name]
                        .iter()
                        .zip(&test)
                        .filter_map(|(p, r)| {
                            (geo.contains_key(&r.s) && geo.contains_key(&r.b)).then_some(*p)
                        })
                        .collect(),
                );
            }
        }
        dump(db, arm, &results, "structure")?;
        conditioned(db, arm, &results, &b)?;
    }
    Ok(())
}
fn conditioned(
    db: &Data,
    arm: &str,
    results: &Map<String, Vec<Point>>,
    test: &[&Row],
) -> Result<()> {
    let mut panels = Map::<_, Vec<_>>::new();
    for (i, r) in test.iter().enumerate() {
        if !r.unsafe_t && !r.transition {
            panels.entry((r.panel, r.t.to_bits())).or_default().push(i);
        }
    }
    let mut preds = Map::new();
    for mut p in panels.into_values() {
        if p.len() < 4
            || p.iter()
                .map(|&i| &db.mol[test[i].b].key)
                .collect::<Set<_>>()
                .len()
                != p.len()
        {
            continue;
        }
        p.sort_by_key(|&i| hash(&format!("adaptation/{}", test[i].n)));
        for (name, v) in results {
            let delta = v[p[3]].y - v[p[3]].p;
            for &i in &p[..3] {
                for (label, d) in [("one", delta), ("zero", 0.)] {
                    preds
                        .entry(format!("{label}_{name}"))
                        .or_insert_with(Vec::new)
                        .push(Point {
                            p: (v[i].p + d).min(-1e-10),
                            ..v[i]
                        });
                }
            }
        }
    }
    dump(db, &format!("{arm}_conditioned"), &preds, "one_structure")?;
    Ok(())
}
