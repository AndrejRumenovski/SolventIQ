use super::*;
use smartcore::{
    ensemble::random_forest_regressor::{
        RandomForestRegressor as RF, RandomForestRegressorParameters as Params,
    },
    linalg::basic::matrix::DenseMatrix,
};
pub fn run(d: &Data) -> Result<()> {
    let mut geo = Map::new();
    for r in rows("research/phase_2/steric.csv")? {
        geo.insert(
            d.ids[&r[0]],
            r.iter()
                .skip(2)
                .take(5)
                .map(str::parse::<f64>)
                .collect::<Result<Vec<_>, _>>()?,
        );
    }
    let mut results = Map::new();
    let mut reference = Map::new();
    let mut trace = csv::Writer::from_path(format!("{TRACE}/forest.csv"))?;
    trace.write_record([
        "arm",
        "id",
        "group",
        "fold",
        "new_scaffold",
        "new_solvent",
        "truth",
        "prediction",
    ])?;
    for arm in ["A", "A25", "A50", "B", "C", "D", "G", "A3d", "E"] {
        let eligible = |r: &&Row| {
            !matches!(arm, "E" | "A3d") || geo.contains_key(&r.s) && geo.contains_key(&r.b)
        };
        let groups = d
            .pure
            .iter()
            .filter(eligible)
            .filter(|r| r.fold >= 2)
            .map(|r| r.group)
            .collect::<Set<_>>();
        let n = groups.len()
            / match arm {
                "A25" => 4,
                "A50" => 2,
                _ => 1,
            };
        let kept = groups.into_iter().take(n).collect::<Set<_>>();
        let train = d
            .pure
            .iter()
            .filter(eligible)
            .filter(|r| kept.contains(&r.group))
            .collect::<Vec<_>>();
        let test = d
            .pure
            .iter()
            .filter(eligible)
            .filter(|r| r.fold <= 1)
            .collect::<Vec<_>>();
        let scaff = train
            .iter()
            .map(|r| &d.mol[r.s].scaffold)
            .collect::<Set<_>>();
        let solv = train.iter().map(|r| &d.mol[r.b].key).collect::<Set<_>>();
        let clock = Instant::now();
        let encode = |v: &[&Row]| -> Result<_> {
            let raw = v
                .iter()
                .map(|r| -> Result<_> {
                    let a = d.feat(r.s);
                    let b = d.feat(r.b);
                    let mut x = solventiq_ml::inputs(a, b, r.t)?.to_vec();
                    let (p, q) = (a.descriptors, b.descriptors);
                    if matches!(arm, "C" | "G") {
                        x.extend([
                            p[2] * q[3],
                            p[3] * q[2],
                            p[4] / p[0],
                            q[4] / q[0],
                            p[5] * q[5],
                            p[6] / p[0],
                            a.tanimoto(b),
                        ])
                    }
                    for m in [r.s, r.b] {
                        if matches!(arm, "B" | "G") {
                            for token in ["c", "N", "C(=O)", "O", "S", "F", "Cl", "#", "@"] {
                                x.push(d.mol[m].raw.matches(token).count() as f64)
                            }
                        }
                        if arm == "E" {
                            x.extend_from_slice(&geo[&m]);
                        }
                        if arm == "D" {
                            let mut bits = [0u64; 2];
                            for (j, w) in d.feat(m).fingerprint.iter().enumerate() {
                                bits[j % 2] |= w
                            }
                            for w in bits {
                                for i in 0..64 {
                                    x.push(((w >> i) & 1) as f64)
                                }
                            }
                        }
                    }
                    Ok(x)
                })
                .collect::<Result<Vec<_>>>()?;
            Ok((DenseMatrix::from_2d_vec(&raw)?, raw[0].len()))
        };
        let (x, dim) = encode(&train)?;
        let (q, _) = encode(&test)?;
        let y = train.iter().map(|r| r.y).collect::<Vec<_>>();
        let enc = clock.elapsed().as_secs_f64();
        let t = Instant::now();
        let model = RF::fit(
            &x,
            &y,
            Params::default()
                .with_n_trees(36)
                .with_max_depth(15)
                .with_min_samples_leaf(5)
                .with_m(10)
                .with_seed(192),
        )?;
        let fit = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let pred = model.predict(&q)?;
        let inf = t.elapsed().as_secs_f64();
        let bytes = serde_json::to_string(&model)?;
        let mut loss = vec![];
        let mut delta = vec![];
        let mut strata = Map::<_, Vec<_>>::new();
        for (r, p) in test.iter().zip(pred) {
            let new = !scaff.contains(&d.mol[r.s].scaffold);
            let s = !solv.contains(&d.mol[r.b].key);
            trace.serialize((arm, r.n, r.group, r.fold, new, s, r.y, p))?;
            let e = (p - r.y).abs();
            loss.push(Error {
                g: r.group,
                cal: r.fold == 1,
                e,
                scale: 1.,
            });
            if r.fold == 1 {
                continue;
            }
            if matches!(arm, "A" | "A3d") {
                reference.insert(r.n, e);
            }
            delta.push((r.group, e - reference[&r.n]));
            for (name, ok) in [
                ("all", true),
                ("scaffold", new),
                ("solvent", s),
                ("quality", r.quality),
            ] {
                if ok {
                    strata.entry(name).or_default().push((r.group, e));
                }
            }
        }
        let stats=strata.into_iter().map(|(k,v)|(k,json!({"rows":v.len(),"groups":v.iter().map(|x|x.0).collect::<Set<_>>().len(),"mae":v.iter().map(|x|x.1).sum::<f64>()/v.len() as f64}))).collect::<Map<_,_>>();
        eprintln!("{arm},{enc},{fit},{inf}");
        results.insert(arm,json!({"features":dim,"train_groups":n,"train_rows":train.len(),"json_bytes":bytes.len(),"nodes":bytes.matches("\"split_feature\"").count(),"evaluation":stats,"bands":bands(&loss),"paired_vs_A":paired(&delta)}));
    }
    trace.flush()?;
    save("forest", results)
}
