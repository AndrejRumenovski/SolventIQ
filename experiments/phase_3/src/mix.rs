use super::*;
type Pair = (f64, f64);
fn h(z: f64) -> f64 {
    4. * z * (1. - z)
}
fn predict(name: &str, z: f64, a: f64, b: f64, refs: &[Pair]) -> f64 {
    let l = |x: f64| a * x + b * (1. - x);
    if z == 0. || z == 1. || refs.is_empty() || name == "line" {
        return l(z);
    }
    if name == "segment" {
        let mut ends = [(0., b), (1., a)];
        for &r in refs {
            if r.0 <= z && r.0 > ends[0].0 {
                ends[0] = r
            }
            if r.0 > z && r.0 < ends[1].0 {
                ends[1] = r
            }
        }
        let [(x, y), (t, v)] = ends;
        return y + (z - x) * (v - y) / (t - x);
    }
    let (x, y) = refs[0];
    let u = (y - l(x)) / h(x);
    let mut excess = u;
    if name == "gp" {
        let k = |x: f64, y: f64| (-2. * (x - y).powi(2)).exp();
        excess *= k(z, x)
    }
    if refs.len() == 2 {
        let (t, v) = refs[1];
        let w = (v - l(t)) / h(t);
        excess = match name {
            "constant" => (u + w) / 2.,
            "rk" => u + (w - u) * (z - x) / (t - x),
            _ => {
                let c = (-2. * (x - t).powi(2)).exp();
                let k = |x: f64| (-2. * (x - z).powi(2)).exp();
                (k(x) * (u - c * w) + k(t) * (w - c * u)) / (1. - c * c)
            }
        };
    }
    l(z) + h(z) * excess
}
struct Point {
    id: usize,
    g: usize,
    cal: bool,
    z: f64,
    a: f64,
    b: f64,
    y: f64,
}
pub fn run() -> Result<()> {
    let mut sweeps = Map::<_, Vec<_>>::new();
    for r in csv::Reader::from_path(format!("{RAW}/final/mixtures.csv"))?.records() {
        let r = r?;
        let Some(basis) = r[0].strip_suffix("_linear_log") else {
            continue;
        };
        let p = Point {
            id: r[1].parse()?,
            g: r[3].parse()?,
            cal: r[4].parse()?,
            z: r[5].parse()?,
            a: r[6].parse()?,
            b: r[7].parse()?,
            y: r[8].parse()?,
        };
        ensure!((predict("line", p.z, p.a, p.b, &[]) - r[9].parse::<f64>()?).abs() < 1e-10);
        sweeps
            .entry((basis.to_owned(), r[2].parse::<usize>()?))
            .or_default()
            .push(p);
    }
    let mut log = csv::Writer::from_path(format!("{TRACE}/mix.csv"))?;
    log.write_record([
        "task", "sweep", "id", "group", "cal", "a", "b", "z", "y", "p", "anchors",
    ])?;
    let mut out = Map::new();
    for basis in ["mass", "mole"] {
        for k in 0..=2 {
            for common in [false, true] {
                for name in ["line", "segment", "constant", "gp", "rk"] {
                    if (k == 0 && name != "line") || (name == "rk" && k < 2) {
                        continue;
                    }
                    let code = format!("{basis}_{k}_{name}{}", if common { "_common" } else { "" });
                    let mut errors = vec![];
                    let mut paired_line = vec![];
                    let mut loc = vec![];
                    let mut mag = vec![];
                    let mut regret = vec![];
                    let mut invalid = 0;
                    let (mut tp, mut fp, mut pos, mut n) = (0, 0, 0, 0);
                    for ((b, id), v) in &sweeps {
                        let omit = if common { 2 } else { k };
                        if b != basis || v.len() <= omit {
                            continue;
                        }
                        let mut rows = v.iter().collect::<Vec<_>>();
                        let mut anchors = vec![];
                        for target in [0.5, 0.25].iter().take(omit) {
                            let j = rows
                                .iter()
                                .enumerate()
                                .min_by(|(_, p), (_, q)| {
                                    (p.z - target).abs().total_cmp(&(q.z - target).abs())
                                })
                                .unwrap()
                                .0;
                            anchors.push(rows.remove(j));
                        }
                        let refs = anchors[..k].iter().map(|p| (p.z, p.y)).collect::<Vec<_>>();
                        let ids = anchors[..k]
                            .iter()
                            .map(|p| p.id.to_string())
                            .collect::<Vec<_>>()
                            .join("|");
                        let (a, b) = (v[0].a, v[0].b);
                        let mut grid = vec![(0., b, b), (1., a, a)];
                        for p in rows {
                            let z = p.z;
                            let pred = predict(name, z, a, b, &refs);
                            ensure!(
                                pred.is_finite()
                                    && (pred
                                        - predict(
                                            name,
                                            1. - z,
                                            b,
                                            a,
                                            &refs
                                                .iter()
                                                .map(|&(x, y)| (1. - x, y))
                                                .collect::<Vec<_>>()
                                        ))
                                    .abs()
                                        < 1e-8
                            );
                            log.serialize((&code, id, p.id, p.g, p.cal, a, b, z, p.y, pred, &ids))?;
                            let e = (pred - p.y).abs();
                            errors.push(Error {
                                g: p.g,
                                cal: p.cal,
                                e,
                                scale: 1.,
                            });
                            if p.cal {
                                continue;
                            }
                            let truth = p.y > a.max(b) + 0.1;
                            let alert = pred > a.max(b) + 0.1 && pred < 0.;
                            paired_line
                                .push((p.g, e - (p.y - predict("line", z, a, b, &[])).abs()));
                            n += 1;
                            tp += usize::from(truth && alert);
                            fp += usize::from(!truth && alert);
                            pos += usize::from(truth);
                            invalid += usize::from(pred >= 0. || 10f64.powf(pred) == 0.);
                            grid.push((z, p.y, pred));
                        }
                        if !v[0].cal {
                            let best = grid.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                            let picked = grid.iter().max_by(|a, b| a.2.total_cmp(&b.2)).unwrap();
                            loc.push(f64::from(picked.1 == best.1));
                            mag.push((best.1 - picked.2).abs());
                            regret.push(best.1 - picked.1);
                        }
                    }
                    out.insert(code,json!({"n":n,"sweeps":loc.len(),"mae":errors.iter().filter(|x|!x.cal).map(|x|x.e).sum::<f64>()/n as f64,"invalid":invalid,"tp":tp,"fp":fp,"positives":pos,"recall":ratio(tp as f64,pos as f64),"precision":ratio(tp as f64,(tp+fp) as f64),"fpr":ratio(fp as f64,(n-pos) as f64),"peak_hit":mean(&loc),"peak_size_error":mean(&mag),"regret":mean(&regret),"paired_vs_line":paired(&paired_line),"bands":bands(&errors)}));
                }
            }
        }
    }
    log.flush()?;
    save("mix", out)
}
#[test]
fn symmetric() {
    for name in ["line", "rk", "gp", "constant", "segment"] {
        for i in 0..=100 {
            let z = i as f64 / 100.;
            let p = predict(name, z, -2., -3., &[(0.5, -1.), (0.2, -2.)]);
            let q = predict(name, 1. - z, -3., -2., &[(0.5, -1.), (0.8, -2.)]);
            assert!((p - q).abs() < 1e-12);
            if i == 0 || i == 100 {
                assert_eq!(p, -3. + z);
            }
        }
    }
}
