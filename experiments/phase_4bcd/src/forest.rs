//! Component-split research only. Fold zero never enters development scoring.
use super::*;
use smartcore::{
    ensemble::random_forest_regressor::{
        RandomForestRegressor as Forest, RandomForestRegressorParameters as Params,
    },
    linalg::basic::matrix::DenseMatrix,
};
type Model = Forest<f64, f64, DenseMatrix<f64>, Vec<f64>>;

fn topology(smiles: &str) -> Result<Vec<f64>> {
    let m = solventiq_chemistry::graph(smiles)?;
    let mut h = vec![0.; 17];
    for (i, a) in m.atoms() {
        h[match a.element.atomic_number() {
            6 => 0,
            7 => 1,
            8 => 2,
            9 => 3,
            16 => 4,
            17 => 5,
            35 => 6,
            15 => 7,
            _ => 8,
        }] += 1.;
        h[9] += f64::from(a.aromatic);
        h[10] += f64::from(a.charge).abs();
        h[11] += f64::from(a.isotope.is_some());
        h[12] += m.degree(i) as f64 / 2.;
        h[13] += (m.degree(i) as f64).powi(2);
        for (j, b) in m.neighbors(i) {
            let order = m.bond(b).order.order_value();
            h[14] += 0.5 * f64::from(order == Some(2.));
            h[15] += 0.5 * f64::from(order == Some(3.));
            h[16] += f64::from(
                a.element.atomic_number() == 6
                    && m.atom(j).element.atomic_number() == 8
                    && order == Some(2.),
            );
        }
    }
    Ok(h)
}
fn encode(
    d: &Data,
    r: &Row,
    arm: &str,
    graph: &[Vec<f64>],
    geo: &Map<usize, Vec<f64>>,
) -> Result<Vec<f64>> {
    let (a, b) = (d.feat(r.s), d.feat(r.b));
    let mut v = solventiq_ml::inputs(a, b, r.t)?.to_vec();
    let (p, q) = (a.descriptors, b.descriptors);
    if matches!(arm, "D" | "G") {
        v.extend([p[2] * q[3], p[3] * q[2], p[5] * q[5], a.tanimoto(b)])
    }
    if matches!(arm, "F" | "G") {
        v.extend([
            p[4] / p[0],
            q[4] / q[0],
            p[6] / p[0],
            (p[5] - q[5]).abs() / r.t,
            300. / r.t,
        ])
    }
    for m in [r.s, r.b] {
        if matches!(arm, "B" | "G") {
            v.extend(&graph[m])
        }
        if arm == "C" {
            let mut bits = [0u64; 2];
            for (i, w) in d.feat(m).fingerprint.iter().enumerate() {
                bits[i % 2] |= w;
            }
            for w in bits {
                for i in 0..64 {
                    v.push(((w >> i) & 1) as f64)
                }
            }
        }
        if arm == "E" {
            v.extend(&geo[&m])
        }
    }
    ensure!(v.iter().all(|x| x.is_finite()));
    Ok(v)
}
pub fn run(d: &Data, score: bool) -> Result<()> {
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
    let graph = d
        .mol
        .iter()
        .map(|m| {
            if m.fp.is_some() {
                topology(&m.raw)
            } else {
                Ok(vec![])
            }
        })
        .collect::<Result<Vec<_>>>()?;
    let stage = if score { "score" } else { "dev" };
    let mut log = csv::Writer::from_path(format!("{TRACE}/{stage}.csv"))?;
    log.write_record([
        "arm",
        "id",
        "group",
        "fold",
        "truth",
        "pred",
        "quality",
        "strict",
        "new_scaffold",
        "new_solvent",
        "dsc",
        "ambiguous",
    ])?;
    let mut trials = csv::Writer::from_path(format!("{OUT}/{stage}_trials.csv"))?;
    trials.write_record([
        "trial",
        "arm",
        "depth",
        "leaf",
        "seed",
        "rows",
        "train_groups",
        "columns",
        "encode_s",
        "train_s",
        "predict_s",
        "bytes",
        "reload_s",
        "mae",
        "rmse",
        "invalid",
        "serialize_s",
    ])?;
    let mut configs = vec![];
    for arm in [
        "A", "B", "C", "D", "E0", "E", "F", "G", "quality", "A25", "A50",
    ] {
        configs.push((arm, 15, 5, 192u64));
    }
    for arm in ["A", "G"] {
        for (depth, leaf, seed) in [(11, 10, 192), (19, 3, 192), (15, 5, 7391), (15, 5, 981)] {
            configs.push((arm, depth, leaf, seed));
        }
    }
    let mut best = (f64::INFINITY, 0);
    let winner = if score {
        fs::read_to_string(format!("{OUT}/choice.txt"))?
            .trim()
            .parse::<usize>()?
    } else {
        0
    };
    let mut summary = Map::new();
    let mut reference = Map::new();
    for (index, (arm, depth, leaf, seed)) in configs.into_iter().enumerate() {
        if score && index != 0 && index != winner {
            continue;
        }
        let eligible = |r: &&Row| {
            !matches!(arm, "E0" | "E") || geo.contains_key(&r.s) && geo.contains_key(&r.b)
        };
        let groups = d
            .pure
            .iter()
            .filter(eligible)
            .filter(|r| r.fold >= 3)
            .map(|r| r.group)
            .collect::<Set<_>>();
        let n = groups.len()
            / match arm {
                "A25" => 4,
                "A50" => 2,
                _ => 1,
            };
        let kept = groups.into_iter().take(n).collect::<Set<_>>();
        let mut train = d
            .pure
            .iter()
            .filter(eligible)
            .filter(|r| kept.contains(&r.group))
            .collect::<Vec<_>>();
        if arm == "quality" {
            train.extend(train.clone().into_iter().filter(|r| r.quality))
        }
        let query = d
            .pure
            .iter()
            .filter(eligible)
            .filter(|r| if score { r.fold < 2 } else { r.fold == 2 })
            .collect::<Vec<_>>();
        ensure!(query.iter().all(|r| !kept.contains(&r.group)));
        let scaff = train
            .iter()
            .map(|r| &d.mol[r.s].scaffold)
            .collect::<Set<_>>();
        let sol = train.iter().map(|r| &d.mol[r.b].key).collect::<Set<_>>();
        let start = Instant::now();
        let matrix = |v: &[&Row]| -> Result<_> {
            let x = v
                .iter()
                .map(|r| encode(d, r, arm, &graph, &geo))
                .collect::<Result<Vec<_>>>()?;
            Ok((DenseMatrix::from_2d_vec(&x)?, x[0].len()))
        };
        let (x, dim) = matrix(&train)?;
        let (q, _) = matrix(&query)?;
        let y = train.iter().map(|r| r.y).collect::<Vec<_>>();
        let enc = start.elapsed().as_secs_f64();
        let start = Instant::now();
        let model = Model::fit(
            &x,
            &y,
            Params::default()
                .with_n_trees(36)
                .with_max_depth(depth)
                .with_min_samples_leaf(leaf)
                .with_m(10)
                .with_seed(seed),
        )?;
        let fit = start.elapsed().as_secs_f64();
        let start = Instant::now();
        let pred = model.predict(&q)?;
        let infer = start.elapsed().as_secs_f64();
        let start = Instant::now();
        let bytes = serde_json::to_vec(&model)?;
        let ser = start.elapsed().as_secs_f64();
        fs::write(format!("{TRACE}/trial-{index}.json"), &bytes)?;
        let start = Instant::now();
        let reloaded: Model = serde_json::from_slice(&bytes)?;
        let reload = start.elapsed().as_secs_f64();
        ensure!(
            reloaded.predict(&q)? == pred && pred.iter().all(|p| p.is_finite()),
            "model reload"
        );
        let mut loss = vec![];
        let mut deltas = vec![];
        let mut strata = Map::<_, Vec<_>>::new();
        let mut invalid = 0;
        for (r, p) in query.iter().zip(pred) {
            let s = !scaff.contains(&d.mol[r.s].scaffold);
            let u = !sol.contains(&d.mol[r.b].key);
            log.serialize((
                index,
                r.n,
                r.group,
                r.fold,
                r.y,
                p,
                r.quality,
                r.strict,
                s,
                u,
                r.ideal.is_some(),
                r.ambiguous,
            ))?;
            let err = (p - r.y).abs();
            loss.push(Error {
                g: r.group,
                e: err,
                cal: r.fold == 1,
                scale: 1.,
            });
            if r.fold == 1 {
                continue;
            }
            invalid += usize::from(p >= 0.);
            let base = *reference.entry(r.n).or_insert(err);
            deltas.push((r.group, err - base));
            for (k, ok) in [
                ("all", true),
                ("scaffold", s),
                ("solvent", u),
                ("quality", r.quality),
                ("strict", r.strict),
                ("identified", !r.ambiguous),
                ("dsc", r.ideal.is_some()),
            ] {
                if ok {
                    strata.entry(k).or_default().push((r.group, err))
                }
            }
        }
        let a = &strata["all"];
        let mae = a.iter().map(|z| z.1).sum::<f64>() / a.len() as f64;
        let rmse = (a.iter().map(|z| z.1 * z.1).sum::<f64>() / a.len() as f64).sqrt();
        trials.write_record(format!("{index},{arm},{depth},{leaf},{seed},{},{},{dim},{enc},{fit},{infer},{},{reload},{mae},{rmse},{invalid},{ser}",train.len(),kept.len(),bytes.len()).split(','))?;
        trials.flush()?;
        log.flush()?;
        eprintln!("{stage} trial {index} {arm}: {mae}");
        if !score && !matches!(arm, "E0" | "E" | "A25" | "A50") && seed == 192 && mae < best.0 {
            best = (mae, index)
        }
        let report=strata.into_iter().map(|(k,v)|{
 let mut g=Map::<_,Vec<_>>::new(); for &(id,e) in &v{g.entry(id).or_default().push(e)}
 (k,json!({"n":v.len(),"groups":g.len(),"mae":v.iter().map(|p|p.1).sum::<f64>()/v.len() as f64,"worst":g.values().map(|a|mean(a)).fold(0.,f64::max)}))
 }).collect::<Map<_,_>>();
        summary.insert(index,json!({"strata":report,"paired_vs_A":paired(&deltas),"bands":if score{bands(&loss)}else{V::Null}}));
    }
    if !score {
        fs::write(format!("{OUT}/choice.txt"), format!("{}\n", best.1))?;
    }
    save(stage, summary)
}
#[test]
fn graph_invariance() {
    for (x, y) in [
        ("CC(O)C", "CC(C)O"),
        ("CC(=O)O", "OC(C)=O"),
        ("c1ccccc1", "c1cccc(c1)"),
    ] {
        assert_eq!(topology(x).unwrap(), topology(y).unwrap())
    }
    assert_ne!(topology("CCN").unwrap(), topology("CC[NH3+]").unwrap());
}
