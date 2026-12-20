//! Split each isothermal panel before choosing any reference. Acquisition sees only
//! identities and prior covariance. The target table is read only for scoring.
use super::*;
const K: [usize; 6] = [0, 1, 2, 3, 5, 10];
fn prior(a: &Features, b: &Features) -> f64 {
    let sd = [100., 7., 1., 2., 40., 2., 3., 1.];
    let d: f64 = (0..8)
        .map(|i| ((a.descriptors[i] - b.descriptors[i]) / sd[i]).powi(2))
        .sum();
    0.42 + 0.19 * (-d * 0.22).exp() + 0.09 * a.tanimoto(b)
}
fn update(c: &mut DMatrix<f64>, p: usize) -> Vec<f64> {
    let col = c.column(p).into_owned();
    let den = c[(p, p)] + 0.0324;
    let gain = &col / den;
    *c -= &gain * col.transpose();
    gain.as_slice().to_vec()
}
fn run_panel(
    db: &Data,
    pan: &[&Row],
    bases: &Map<usize, [f64; 3]>,
    policy: &str,
    log: &mut Vec<Prediction>,
) {
    let n = pan.len();
    let b = |i: usize| db.feat(pan[i].b);
    let initial = DMatrix::from_fn(n, n, |i, j| prior(b(i), b(j)));
    let mut c = initial.clone();
    let mut gp = vec![0.; n];
    let mut gpmed = gp.clone();
    let mut chosen: Vec<usize> = vec![];
    for k in 0..=(n - 3).min(10) {
        if K.contains(&k) {
            for i in 0..3 {
                let r = pan[i];
                let [base, med, rf] = bases[&r.n];
                let scale = (c[(i, i)] + 0.0324).sqrt();
                let mut emit = |method: &'static str, p: f64| {
                    log.push(Prediction {
                        n,
                        k,
                        method,
                        row: Point::new(r, p.min(-1e-10), scale),
                        panel: pan[0].n,
                        invalid: !physical(p),
                    })
                };
                emit("kriging", base + gp[i]);
                emit("median_gp", med + gpmed[i]);
                emit("blind", base);
                let mut shift = 0.;
                let mut dm = 0.;
                let mut dr = 0.;
                let mut mb = 0.;
                for &j in &chosen {
                    let t = pan[j];
                    let m = bases[&t.n];
                    shift += t.y - m[0];
                    dm += t.y - m[1];
                    dr += t.y - m[2];
                    mb += m[0];
                }
                let l = k.max(1) as f64;
                mb /= l;
                shift /= l;
                emit("offset", base + shift);
                emit("median_offset", med + dm / l);
                emit("rf_offset", rf + dr / l);
                let mut num = 0.;
                let mut den = 0.;
                for &j in &chosen {
                    let s = pan[j];
                    let h = bases[&s.n][0] - mb;
                    num += h * (s.y - mb - shift);
                    den += h * h;
                }
                emit(
                    "affine",
                    base + shift + (base - mb) * (num - den) / (den + 0.3),
                );
                let closest = chosen
                    .iter()
                    .max_by(|&&u, &&v| initial[(u, i)].total_cmp(&initial[(v, i)]));
                emit(
                    "nearest",
                    base + closest.map_or(0., |&j| pan[j].y - bases[&pan[j].n][0]),
                );
            }
        }
        if k == 10 || k + 3 == n {
            break;
        }
        let score = |j: usize| match policy {
            "random" => -(j as f64),
            "diverse" => -chosen.iter().map(|&u| initial[(u, j)]).fold(0., f64::max),
            "similar" => (0..3).map(|i| initial[(i, j)]).sum(),
            "entropy" => c[(j, j)],
            _ => (0..3)
                .map(|i| c[(i, j)].powi(2) / (c[(j, j)] + 0.0324))
                .sum(),
        };
        let j = (3..n)
            .filter(|u| !chosen.contains(u))
            .max_by(|&u, &v| score(u).total_cmp(&score(v)).then(v.cmp(&u)))
            .unwrap();
        let r = pan[j];
        let err = r.y - bases[&r.n][0] - gp[j];
        let err2 = r.y - bases[&r.n][1] - gpmed[j];
        for (i, w) in update(&mut c, j).into_iter().enumerate() {
            gp[i] += w * err;
            gpmed[i] += w * err2;
        }
        chosen.push(j);
    }
}
struct Prediction {
    n: usize,
    k: usize,
    method: &'static str,
    row: Point,
    panel: usize,
    invalid: bool,
}
pub fn run(db: &Data) -> Result<()> {
    let mut bases = Map::new();
    for r in rows(&format!("{}/blind.csv", db.raw))? {
        let idx = match &r[0] {
            "blend" => 0,
            "median" => 1,
            "rf" => 2,
            _ => continue,
        };
        let a = bases.entry(r[1].parse::<usize>()?).or_insert([f64::NAN; 3]);
        a[idx] = r[5].parse()?;
    }
    ensure!(bases.values().flatten().all(|x| x.is_finite()));
    let mut panels = Map::<_, Vec<_>>::new();
    for r in &db.pure {
        if db.train(r.fold) || r.unsafe_t || r.transition {
            continue;
        }
        panels.entry((r.panel, r.t.to_bits())).or_default().push(r);
    }
    let mut valid = vec![];
    for (_, mut p) in panels {
        if p.len() < 4 || p.iter().map(|r| &db.mol[r.b].key).collect::<Set<_>>().len() != p.len() {
            continue;
        }
        p.sort_by_key(|r| {
            hash(&format!(
                "shot7391/{}/{}/{}/{}",
                r.doc, r.panel, r.t, db.mol[r.b].raw
            ))
        });
        valid.push(p);
    }
    let mut out = csv::Writer::from_path(format!("{}/learning.csv", db.out))?;
    let mut trace = csv::Writer::from_path(format!("{}/learning.csv", db.raw))?;
    trace.write_record([
        "policy",
        "panel",
        "candidates",
        "k",
        "method",
        "id",
        "group",
        "cal",
        "y",
        "p",
        "scale",
    ])?;
    out.write_record([
        "population",
        "policy",
        "k",
        "model",
        "panels",
        "systems",
        "solutes",
        "groups",
        "mae",
        "rmse",
        "top1",
        "interval_width",
        "group_coverage",
        "raw_invalid",
        "macro_vs_offset",
        "lo",
        "hi",
        "macro_vs_median_offset",
        "lo_med",
        "hi_med",
        "panel_coverage",
    ])?;
    let dict: Map<_, _> = db.pure.iter().map(|r| (r.n, r)).collect();
    for policy in ["random", "diverse", "similar", "entropy", "integrated"] {
        let mut all = vec![];
        for p in &valid {
            run_panel(db, p, &bases, policy, &mut all);
        }
        for a in &all {
            let p = a.row;
            trace.serialize((
                policy, a.panel, a.n, a.k, a.method, p.id, p.g, p.cal, p.y, p.p, p.scale,
            ))?;
        }
        for cohort in ["fixed", "available"] {
            for k in K {
                let mut arms = Map::<_, Vec<_>>::new();
                let mut invalid = Map::new();
                for p in all
                    .iter()
                    .filter(|r| r.k == k && (cohort == "available" || r.n >= 13))
                {
                    arms.entry(p.method).or_default().push(p.row);
                    *invalid.entry(p.method).or_insert(0) += usize::from(p.invalid && !p.row.cal);
                }
                for (name, v) in &arms {
                    let test: Vec<_> = v.iter().filter(|p| !p.cal).collect();
                    if test.is_empty() {
                        continue;
                    }
                    let s = summary(v);
                    let d = compare(v, &arms["offset"]);
                    let m = compare(v, &arms["median_offset"]);
                    let mut hits = 0;
                    let mut covered = 0;
                    for p in test.chunks_exact(3) {
                        let pred = p.iter().max_by(|x, y| x.p.total_cmp(&y.p)).unwrap();
                        hits += usize::from(p.iter().all(|r| r.y <= pred.y));
                        if let Some(q) = s["scaled90"]["radius"].as_f64() {
                            covered += usize::from(p.iter().all(|r| r.err() <= q * r.scale));
                        }
                    }
                    let n = test.len() / 3;
                    let mut row = vec![
                        cohort.to_string(),
                        policy.to_string(),
                        k.to_string(),
                        name.to_string(),
                        n.to_string(),
                        test.iter()
                            .map(|p| (dict[&p.id].s, dict[&p.id].b))
                            .collect::<Set<_>>()
                            .len()
                            .to_string(),
                        test.iter()
                            .map(|p| dict[&p.id].s)
                            .collect::<Set<_>>()
                            .len()
                            .to_string(),
                    ];
                    for x in [
                        &s["groups"],
                        &s["mae"],
                        &s["rmse"],
                        &json!(hits as f64 / n as f64),
                        &s["scaled90"]["mean_width"],
                        &s["scaled90"]["groups"],
                        &json!(invalid[name]),
                        &d["macro_delta"],
                        &d["ci95"][0],
                        &d["ci95"][1],
                        &m["macro_delta"],
                        &m["ci95"][0],
                        &m["ci95"][1],
                        &if s["scaled90"].is_null() {
                            V::Null
                        } else {
                            json!(covered as f64 / n as f64)
                        },
                    ] {
                        row.push(x.to_string());
                    }
                    out.write_record(row)?;
                }
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn covariance_decreases() {
        let mut x = DMatrix::from_row_slice(2, 2, &[1., 0.4, 0.4, 1.]);
        let w = update(&mut x, 0);
        assert!(w[0] < 1. && w[0] > 0. && x[(1, 1)] < 1. && x[(0, 0)] > 0.);
    }
}
