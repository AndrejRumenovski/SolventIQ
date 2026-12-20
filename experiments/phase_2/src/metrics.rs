use super::*;
pub fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}
pub fn q(x: &[f64], p: f64) -> Option<f64> {
    solventiq_uncertainty::upper(x, p).ok()
}
pub fn interval(x: &[f64]) -> [f64; 2] {
    if x.is_empty() {
        return [f64::NAN; 2];
    }
    let mut state = 731921u64;
    let mut v: Vec<_> = (0..2000)
        .map(|_| {
            (0..x.len())
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    x[state as usize % x.len()]
                })
                .sum::<f64>()
                / x.len() as f64
        })
        .collect();
    v.sort_by(f64::total_cmp);
    [v[49], v[1949]]
}
pub fn paired(groups: &Map<usize, Vec<f64>>) -> V {
    let d: Vec<_> = groups.values().map(|v| mean(v)).collect();
    json!({"groups":d.len(),"macro_delta":mean(&d),"ci95":interval(&d)})
}
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Point {
    pub id: usize,
    pub g: usize,
    pub cal: bool,
    pub y: f64,
    pub p: f64,
    pub scale: f64,
}
impl Point {
    pub fn err(&self) -> f64 {
        (self.y - self.p).abs()
    }
    pub fn new(r: &Row, p: f64, scale: f64) -> Self {
        Self {
            id: r.n,
            g: r.group,
            cal: r.fold == 1,
            y: r.y,
            p,
            scale,
        }
    }
}
pub fn maximum(rows: &[Point], scaled: bool) -> Vec<f64> {
    let mut groups = Map::new();
    for r in rows.iter().filter(|r| r.cal) {
        let e = r.err() / if scaled { r.scale } else { 1. };
        let a = groups.entry(r.g).or_insert(0f64);
        *a = (*a).max(e);
    }
    groups.into_values().collect()
}
pub fn compare(a: &[Point], b: &[Point]) -> V {
    assert_eq!(a.len(), b.len());
    let mut g = Map::<_, Vec<_>>::new();
    for (i, j) in a.iter().zip(b) {
        assert_eq!((i.g, i.id, i.cal, i.y), (j.g, j.id, j.cal, j.y));
        if !i.cal {
            g.entry(i.g).or_default().push(i.err() - j.err());
        }
    }
    paired(&g)
}
pub fn summary(a: &[Point]) -> V {
    assert!(a
        .iter()
        .all(|r| r.p.is_finite() && r.y.is_finite() && r.scale > 0. && r.scale.is_finite()));
    let mut groups = Map::<_, Vec<_>>::new();
    let mut test = vec![];
    let mut cal = vec![];
    for r in a {
        if r.cal {
            cal.push(r.err());
        } else {
            test.push(*r);
            groups.entry(r.g).or_default().push(r.err());
        }
    }
    if test.is_empty() {
        return json!({"n":0});
    }
    let e: Vec<_> = test.iter().map(Point::err).collect();
    let gm: Vec<_> = groups.values().map(|v| mean(v)).collect();
    let coverage = |scores: Vec<f64>, scaled: bool| {
        let Some(radius) = q(&scores, 0.90) else {
            return V::Null;
        };
        let (mut bad, mut good, mut width) = (Set::new(), 0, 0.);
        for r in &test {
            let rad = radius * if scaled { r.scale } else { 1. };
            width += 2. * rad;
            if r.err() <= rad {
                good += 1;
            } else {
                bad.insert(r.g);
            }
        }
        json!({"radius":radius,"mean_width":width/test.len() as f64,"rows":good as f64/test.len() as f64,"groups":1.-bad.len() as f64/groups.len() as f64})
    };
    json!({"n":e.len(),"groups":groups.len(),"mae":mean(&e),"medae":median(e.clone()).unwrap(),"rmse":(e.iter().map(|x|x*x).sum::<f64>()/e.len() as f64).sqrt(),"macro":mean(&gm),"worst_group":gm.iter().copied().fold(0.,f64::max),"invalid":test.iter().filter(|r|!physical(r.p)).count(),"row90":coverage(cal,false),"component90":coverage(maximum(a,false),false),"scaled90":coverage(maximum(a,true),true)})
}
pub fn physical(y: f64) -> bool {
    y.is_finite() && y < 0. && 10f64.powf(y) > 0. && 10f64.powf(y) < 1.
}
pub fn dump(db: &Data, task: &str, arms: &Map<String, Vec<Point>>, control: &str) -> Result<V> {
    let mut out = Map::new();
    let mut csv = csv::Writer::from_path(format!("{}/{task}.csv", db.raw))?;
    csv.write_record([
        "model",
        "id",
        "group",
        "cal",
        "truth",
        "prediction",
        "scale",
    ])?;
    for (k, a) in arms {
        let mut v = summary(a);
        if let Some(b) = arms.get(control) {
            v["vs_control"] = compare(a, b)
        }
        for r in a {
            csv.serialize((k, r.id, r.g, r.cal, r.y, r.p, r.scale))?;
        }
        out.insert(k, v);
    }
    let val = json!(out);
    save(&format!("{}/{task}.json", db.out), &val)?;
    Ok(val)
}
pub fn ridge(x: &[Vec<f64>], y: &[f64], lambda: f64) -> DVector<f64> {
    let m = DMatrix::from_fn(x.len(), x[0].len(), |i, j| x[i][j]);
    let mut g = m.tr_mul(&m);
    for i in 0..g.nrows() {
        g[(i, i)] += lambda;
    }
    g.cholesky()
        .unwrap()
        .solve(&m.tr_mul(&DVector::from_column_slice(y)))
}
pub fn dot(x: &[f64], b: &DVector<f64>) -> f64 {
    assert_eq!(x.len(), b.len());
    x.iter().zip(b).map(|(a, b)| a * b).sum()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grouped_calibration() {
        let a: Vec<_> = (0..20)
            .map(|i| Point {
                id: i,
                g: i / 2,
                cal: true,
                y: -1.,
                p: -(i as f64) - 1.,
                scale: 1.,
            })
            .collect();
        assert_eq!(maximum(&a, false).len(), 10);
        assert_eq!(q(&maximum(&a, false), 0.9), Some(19.));
    }
    #[test]
    fn invalid() {
        for v in [0., 10., -1000., f64::NAN] {
            assert!(!physical(v))
        }
    }
    #[test]
    fn bootstrap() {
        assert_eq!(interval(&[0.2; 3]), interval(&[0.2; 3]));
    }
}
