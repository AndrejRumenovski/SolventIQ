use super::*;
pub struct Series {
    pub v: Vec<Row>,
    pub mid: usize,
}
pub fn series(db: &Data) -> Vec<Series> {
    let mut map = Map::<_, Vec<Row>>::new();
    for &r in &db.pure {
        map.entry((r.panel, r.b)).or_default().push(r);
    }
    map.into_values()
        .filter_map(|mut v| {
            v.sort_by(|a, b| a.t.total_cmp(&b.t));
            let c = v[0].t;
            let h = v.last()?.t;
            if v.len() < 5 || h - c < 20. || v.iter().any(|r| r.unsafe_t) {
                return None;
            }
            let mid = (0..v.len()).min_by(|&a, &b| {
                (v[a].t - (c + h) * 0.5)
                    .abs()
                    .total_cmp(&(v[b].t - (c + h) * 0.5).abs())
            })?;
            if v[mid].t - c < 5. || h - v[mid].t < 5. {
                return None;
            }
            Some(Series { v, mid })
        })
        .collect()
}
pub fn line(t: f64, a: (f64, f64), b: (f64, f64), inv: bool) -> f64 {
    a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0) * if inv { b.0 / t } else { 1. }
}
fn gp(t: f64, v: &[(f64, f64)]) -> f64 {
    let c = v[0].0;
    let k = |x: f64, y: f64| {
        1. + (x - c) * (y - c) / 400. + 0.01 * (-0.5 * ((x - y) / 25.).powi(2)).exp()
    };
    let m = DMatrix::from_fn(v.len(), v.len(), |i, j| {
        k(v[i].0, v[j].0) + if i == j { 0.0004 } else { 0. }
    });
    let a = m.cholesky().unwrap().solve(&DVector::from_iterator(
        v.len(),
        v.iter().map(|z| z.1 - v[0].1),
    ));
    v[0].1
        + v.iter()
            .enumerate()
            .map(|(i, z)| k(t, z.0) * a[i])
            .sum::<f64>()
}
fn three(t: f64, v: &[(f64, f64)]) -> [f64; 4] {
    let (a, b, c) = (v[0], v[1], v[2]);
    let (u, w) = if t < b.0 { (a, b) } else { (b, c) };
    let y = line(t, u, w, false);
    let bend = (b.1 - a.1) * (c.1 - b.1) <= 0.;
    let held = if t < a.0 { a.1 } else { c.1 };
    let f = |x: f64| nalgebra::RowVector3::new(1., 300. / x, (x / 300.).ln());
    let m = nalgebra::Matrix3::from_rows(&[f(a.0), f(b.0), f(c.0)]);
    let coef = m
        .lu()
        .solve(&nalgebra::Vector3::new(a.1, b.1, c.1))
        .unwrap();
    let apel = (f(t) * coef)[0];
    [
        y,
        if bend && (t < a.0 || t > c.0) {
            held
        } else {
            y
        },
        apel,
        gp(t, v),
    ]
}
fn sel(t: f64, a: (f64, f64), b: (f64, f64)) -> Vec<f64> {
    let gap = (b.0 - a.0) / 20.;
    let s = (b.1 - a.1) / gap;
    vec![
        1.,
        (a.0 - 300.) / 40.,
        gap,
        s,
        s.abs(),
        a.1 / 3.,
        (t - a.0) / 20.,
        s * s,
    ]
}
fn anchors(s: &Series, dir: &str) -> (Row, Row, Row) {
    let a = s.v[0];
    let b = s.v[s.mid];
    let c = *s.v.last().unwrap();
    match dir {
        "cold" => (a, b, c),
        "hot" => (c, a, b),
        _ => (b, a, c),
    }
}
pub fn run(db: &Data) -> Result<()> {
    let sets = series(db);
    let mut strata = Map::new();
    let mut cold_cal = vec![];
    for dir in ["cold", "hot", "middle"] {
        let mut x = vec![];
        let mut y = vec![];
        for s in &sets {
            let (r, l, h) = anchors(s, dir);
            if !db.train(r.fold) || r.transition {
                continue;
            }
            let (a, b) = ((l.t, l.y), (h.t, h.y));
            x.push(sel(r.t, a, b));
            y.push(
                if (line(r.t, a, b, true) - r.y).abs() < (line(r.t, a, b, false) - r.y).abs() {
                    1.
                } else {
                    0.
                },
            );
        }
        let beta = ridge(&x, &y, 10.);
        let mut two = Map::<String, Vec<_>>::new();
        let mut three_arm = two.clone();
        let mut bins = Map::<String, Vec<_>>::new();
        for s in &sets {
            let (r, l, h) = anchors(s, dir);
            if db.train(r.fold) {
                continue;
            }
            let t = r.t;
            let (a, b) = ((l.t, l.y), (h.t, h.y));
            let dist = (a.0 - t).max(t - b.0).max(0.);
            let scale = 1. + dist / 20.;
            let dt = line(t, a, b, false);
            let inv = line(t, a, b, true);
            let point = Point::new(&r, dt, scale);
            if r.transition {
                bins.entry("transition_diagnostic".into())
                    .or_default()
                    .push(point);
                continue;
            }
            if dir == "cold" && point.cal {
                cold_cal.push((point, r.doc));
            }
            for k in [
                if r.label { "label" } else { "unknown" },
                if dist <= 15. { "near" } else { "far" },
                if r.quality { "verified" } else { "broad_only" },
            ] {
                bins.entry(k.into()).or_default().push(point);
            }
            for (k, p) in [
                (
                    "constant",
                    if (a.0 - t).abs() <= (b.0 - t).abs() {
                        a.1
                    } else {
                        b.1
                    },
                ),
                ("direct", dt),
                ("inverse", inv),
                (
                    "selector",
                    if dot(&sel(t, a, b), &beta) > 0.5 {
                        inv
                    } else {
                        dt
                    },
                ),
                ("gp", gp(t, &[a, b])),
            ] {
                two.entry(k.into())
                    .or_default()
                    .push(Point::new(&r, p, scale));
            }
            if let Some(j) =
                s.v.iter()
                    .filter(|j| j.t > l.t && j.t < h.t && j.t != t)
                    .min_by(|x, y| {
                        (x.t - 0.5 * (l.t + h.t))
                            .abs()
                            .total_cmp(&(y.t - 0.5 * (l.t + h.t)).abs())
                    })
            {
                let pred = three(t, &[a, (j.t, j.y), b]);
                for (k, p) in ["segment", "shape", "apelblat", "gp"].into_iter().zip(pred) {
                    three_arm
                        .entry(k.into())
                        .or_default()
                        .push(Point::new(&r, p, scale));
                }
            }
        }
        for (k, a) in bins {
            strata.insert(format!("{dir}_{k}"), summary(&a));
        }
        dump(db, &format!("temp2_{dir}"), &two, "direct")?;
        dump(db, &format!("temp3_{dir}"), &three_arm, "segment")?;
    }
    save(&format!("{}/temperature_strata.json", db.out), strata)?;
    // Historical P3 publications. Radius is never fitted to the external outcomes.
    let mut ext = Map::<_, Vec<_>>::new();
    let mut docs = Map::new();
    for r in rows("data/processed/phase_2/external.csv")? {
        let i = docs.len();
        let g = *docs.entry(r[1].to_string()).or_insert(i);
        ext.entry((r[0].parse::<usize>()?, g, &r[6] == "true"))
            .or_default()
            .push((r[4].parse::<f64>()?, r[5].parse::<f64>()?.log10()));
    }
    let mut article = Map::<usize, f64>::new();
    for (p, d) in &cold_cal {
        let a = article.entry(*d).or_default();
        *a = a.max(p.err() / p.scale);
    }
    let rad = q(&article.into_values().collect::<Vec<_>>(), 0.90).unwrap();
    let mut result = Map::new();
    let mut w = csv::Writer::from_path(format!("{}/nist.csv", db.raw))?;
    w.write_record([
        "id",
        "paper",
        "unseen",
        "T",
        "mid",
        "hot",
        "y",
        "direct",
        "inverse",
        "halfwidth",
    ])?;
    for unseen in [false, true] {
        let mut a = vec![];
        let mut b = vec![];
        let mut misses = Set::new();
        let mut papers = Set::new();
        let mut width = vec![];
        let mut good = 0;
        for (&(id, g, new), v) in &ext {
            if unseen && !new {
                continue;
            }
            let (t, y) = v[0];
            let h = *v.last().unwrap();
            let m = *v
                .iter()
                .min_by(|x, z| {
                    (x.0 - 0.5 * (t + h.0))
                        .abs()
                        .total_cmp(&(z.0 - 0.5 * (t + h.0)).abs())
                })
                .unwrap();
            let p = Point {
                id,
                g,
                cal: false,
                y,
                p: line(t, m, h, false),
                scale: 1. + (m.0 - t) / 20.,
            };
            let inv = line(t, m, h, true);
            a.push(p);
            b.push(Point { p: inv, ..p });
            papers.insert(g);
            if p.err() > p.scale * rad {
                misses.insert(g);
            } else {
                good += 1
            }
            width.push(2. * p.scale * rad);
            if !unseen {
                w.serialize((id, g, new, t, m.0, h.0, y, p.p, inv, p.scale * rad))?;
            }
        }
        result.insert(if unseen{"unseen"}else{"all"},json!({"direct":summary(&a),"inverse":summary(&b),"delta":compare(&a,&b),"article_coverage":1.-misses.len()as f64/papers.len()as f64,"row_coverage":good as f64/a.len() as f64,"mean_width":mean(&width),"q":rad}));
    }
    save(&format!("{}/external.json", db.out), result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact() {
        assert!((line(280., (300., -2.), (320., -1.), false) + 3.).abs() < 1e-12);
        let v = [(300., -2.), (310., -1.5), (320., -1.)];
        assert!((three(310., &v)[2] + 1.5).abs() < 1e-10);
    }
}
