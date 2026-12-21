//! Independent EF1 aggregation. Does not invoke the fitted models' forward pass or metric code.
use anyhow::{ensure, Result};
use csv::StringRecord as R;
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs,
};
const OUT: &str = "benchmarks/phase_4e";
const TR: &str = "data/processed/phase_4e";
const OLD: &str = "data/processed/phase_2/final";
fn read(path: &str) -> Result<Vec<R>> {
    Ok(csv::Reader::from_path(path)?
        .records()
        .collect::<csv::Result<_>>()?)
}
fn f(r: &R, k: usize) -> f64 {
    r[k].parse().unwrap()
}
fn id(r: &R, k: usize) -> usize {
    r[k].parse().unwrap()
}
fn eq(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-10, "{x} vs {y}")
}
fn avg(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}
fn median(mut x: Vec<f64>) -> f64 {
    x.sort_by(f64::total_cmp);
    (x[(x.len() - 1) / 2] + x[x.len() / 2]) * 0.5
}
fn bootstrap(g: &Map<usize, Vec<f64>>) -> [f64; 3] {
    let a = g
        .values()
        .map(|v| (v.iter().sum::<f64>(), v.len()))
        .collect::<Vec<_>>();
    let mut rng = 4219u64;
    let mut v = vec![];
    for _ in 0..10000 {
        let (mut s, mut n) = (0., 0);
        for _ in &a {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            let (x, y) = a[rng as usize % a.len()];
            s += x;
            n += y;
        }
        v.push(s / n as f64);
    }
    v.sort_by(f64::total_cmp);
    [
        avg(&g.values().flatten().copied().collect::<Vec<_>>()),
        v[250],
        v[9749],
    ]
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Net {
    schema: String,
    arm: String,
    seed: u64,
    mu: Vec<f64>,
    sd: Vec<f64>,
    w: Vec<f64>,
}
fn forward(m: &Net, x: &[f64]) -> f64 {
    let mut y = -2.5 + m.w[608];
    for j in 0..32 {
        let net = (0..17)
            .map(|i| m.w[32 * i + j] * ((x[i] - m.mu[i]) / m.sd[i]).clamp(-6., 6.))
            .sum::<f64>()
            + m.w[544 + j];
        y += m.w[576 + j] * net.tanh();
    }
    y
}
fn pure() -> Result<()> {
    let mut folds = Map::new();
    let mut papers = Map::new();
    let mut blocks = Map::new();
    let keys = read("research/identity/independent_reference.csv")?
        .into_iter()
        .map(|r| (r[0].to_owned(), r[3].chars().take(14).collect::<String>()))
        .collect::<Map<_, _>>();
    let split = read("data/processed/phase_2/assignments.csv")?;
    let mut start = 0;
    let pure = read(solventiq_core::PURE)?;
    let mut fitted = Map::new();
    for (src, doi) in [(&pure, 12), (&read(solventiq_core::MIX)?, 17)] {
        for (i, r) in src.iter().enumerate() {
            let s = &split[start + i];
            let k = id(s, 3);
            let g = id(s, 2);
            ensure!(id(s, 1) == i + 1 && folds.insert(g, k).is_none_or(|u| u == k));
            ensure!(papers
                .insert(r[doi].trim().to_lowercase(), k)
                .is_none_or(|u| u == k));
            ensure!(blocks.insert(keys[&r[0]].clone(), k).is_none_or(|u| u == k));
        }
        start += src.len();
    }
    ensure!(start == split.len());
    let mut nets = vec![];
    for seed in [192, 7391, 981] {
        let m: Net = serde_json::from_slice(&fs::read(format!("{TR}/final-plain-{seed}.json"))?)?;
        ensure!(
            m.schema == "ef1/32"
                && m.arm == "plain"
                && m.seed == seed
                && m.mu.len() == 17
                && m.sd.len() == 17
                && m.w.len() == 609
                && m.sd.iter().all(|x| *x > 0.)
        );
        nets.push(m);
    }
    let features: Map<String, solventiq_chemistry::Features> =
        serde_json::from_slice(&fs::read("data/processed/phase_2/features.json")?)?;
    let mut errors = Map::<String, Map<usize, Vec<f64>>>::new();
    let mut invalid = Map::new();
    let mut cal = Map::<String, Map<usize, f64>>::new();
    for r in read(&format!("{TR}/final.csv"))? {
        let i = id(&r, 1);
        let g = id(&r, 2);
        let t = id(&r, 3);
        let s = &pure[i - 1];
        let y = f(s, 4).log10();
        let p = f(&r, 5);
        ensure!(id(&split[i - 1], 2) == g && t == folds[&g] && t < 2);
        eq(y, f(&r, 4));
        if &r[0] == "plain" {
            let mut x = features[&s[0]].descriptors.to_vec();
            x.extend(features[&s[3]].descriptors);
            x.push(1000. / f(s, 1));
            eq(nets.iter().map(|n| forward(n, &x)).sum::<f64>() / 3., p);
            ensure!(fitted.insert(i, p).is_none());
        }
        let e = (p.min(-1e-10) - y).abs();
        if t == 0 {
            errors
                .entry(r[0].to_owned())
                .or_default()
                .entry(g)
                .or_default()
                .push(e);
            *invalid.entry(r[0].to_owned()).or_insert(0) += usize::from(p >= 0.);
        } else {
            let v = cal
                .entry(r[0].to_owned())
                .or_default()
                .entry(g)
                .or_default();
            *v = v.max(e);
        }
    }
    println!(
        "{start} assignments, {} DOI strings, {} blocks; {} direct forward matches",
        papers.len(),
        blocks.len(),
        fitted.len()
    );
    for r in read(&format!("{OUT}/final.csv"))? {
        let e = &errors[&r[0]];
        let v = e.values().flatten().copied().collect::<Vec<_>>();
        eq(avg(&v), f(&r, 3));
        eq(
            avg(&v.iter().map(|x| x * x).collect::<Vec<_>>()).sqrt(),
            f(&r, 4),
        );
        ensure!(v.len() == id(&r, 1) && e.len() == id(&r, 2) && id(&r, 5) == invalid[&r[0]]);
        let mut c = cal[&r[0]].values().copied().collect::<Vec<_>>();
        c.sort_by(f64::total_cmp);
        let q = c[((c.len() + 1) * 9).div_ceil(10) - 1];
        let hits = e.values().filter(|v| v.iter().all(|x| *x <= q)).count();
        for row in read(&format!("{OUT}/calibration.csv"))?
            .iter()
            .filter(|row| row[0] == r[0] && &row[2] == "constant")
        {
            eq(f(row, 12), hits as f64 / e.len() as f64);
            eq(f(row, 13), q * 2.);
        }
        println!("{} {:?}", &r[0], bootstrap(e));
    }
    let mut nist = Map::<_, bool>::new();
    for r in read(&format!("{OLD}/nist.csv"))? {
        *nist.entry(id(&r, 1)).or_insert(true) &= (f(&r, 6) - f(&r, 7)).abs() <= f(&r, 9);
    }
    ensure!(nist.len() == 151 && nist.values().filter(|&&v| v).count() == 136);
    let mut fast = vec![];
    let mut prior = vec![];
    for r in read(&format!("{OLD}/fastsolv.csv"))? {
        let i = id(&r, 0);
        let y = f(&pure[i - 1], 4).log10();
        eq(y, f(&r, 2));
        fast.push((f(&r, 3) - y).abs());
        prior.push((fitted[&i] - y).abs());
    }
    ensure!(fast.len() == 21037);
    eq(avg(&fast), 0.4178274903013814);
    eq(avg(&prior), f(&read(&format!("{OUT}/external.csv"))?[3], 4));
    println!(
        "151 papers; 136 complete. External {} rows, mapped {} plain {}",
        fast.len(),
        avg(&fast),
        avg(&prior)
    );
    Ok(())
}
fn shots() -> Result<()> {
    let mut v = Map::<(usize, String, usize), Vec<(usize, usize, f64, f64)>>::new();
    for r in csv::Reader::from_path(format!("{TR}/shots.csv"))?.records() {
        let r = r?;
        if &r[0] == "3"
            && &r[6] == "false"
            && matches!(
                &r[3],
                "plain_gp"
                    | "blend_gp"
                    | "contrast_gp"
                    | "rank_gp"
                    | "blend_half"
                    | "contrast_half"
                    | "contrast_adaptive"
            )
        {
            v.entry((id(&r, 1), r[3].to_string(), id(&r, 2)))
                .or_default()
                .push((id(&r, 4), id(&r, 5), f(&r, 7), f(&r, 8)));
        }
    }
    let keys = v
        .keys()
        .map(|(k, s, _)| (*k, s.clone()))
        .collect::<Set<_>>();
    let mut w = csv::Writer::from_path(format!("{OUT}/paired.csv"))?;
    w.write_record(
        "k,model,control,panels,groups,mae,lo,hi,delta,dl,dh,hit_delta,hl,hh".split(','),
    )?;
    for (k, name) in keys {
        let control = if k >= 5 { "blend_half" } else { "blend_gp" };
        let mut abs = Map::<_, Vec<_>>::new();
        let mut delta = abs.clone();
        let mut dh = abs.clone();
        let mut n = 0;
        let mut hits = 0;
        for ((b, s, id), a) in &v {
            if k != *b || s != &name {
                continue;
            }
            let old = &v[&(k, control.to_owned(), *id)];
            let hit = |p: &[(usize, usize, f64, f64)]| {
                let best = p.iter().rev().max_by(|x, y| x.3.total_cmp(&y.3)).unwrap();
                p.iter().all(|x| x.2 <= best.2)
            };
            ensure!(a.len() == 3);
            let g = a[0].1;
            for (x, y) in a.iter().zip(old) {
                ensure!(x.0 == y.0 && x.2 == y.2 && x.1 == g);
                let e = (x.2 - x.3).abs();
                abs.entry(g).or_default().push(e);
                delta.entry(g).or_default().push(e - (y.2 - y.3).abs());
            }
            hits += usize::from(hit(a));
            dh.entry(g)
                .or_default()
                .push(f64::from(hit(a)) - f64::from(hit(old)));
            n += 1;
        }
        let e = bootstrap(&abs);
        let d = bootstrap(&delta);
        let h = bootstrap(&dh);
        let summary = read(&format!("{OUT}/shots.csv"))?
            .into_iter()
            .find(|x| &x[0] == "3" && id(x, 1) == k && x[2] == name && &x[3] == "available")
            .unwrap();
        eq(f(&summary, 6), e[0]);
        eq(f(&summary, 8), hits as f64 / n as f64);
        if control == "blend_gp" {
            eq(d[0], f(&summary, 19));
            eq(h[0], f(&summary, 22));
        }
        w.serialize((k, name, control, n, abs.len(), e, d, h))?;
    }
    Ok(())
}
fn binary() -> Result<()> {
    let mut a = Map::<_, (Vec<f64>, usize, usize, usize)>::new();
    for r in read(&format!("{TR}/binary.csv"))? {
        if &r[4] == "0" {
            let v = a.entry((r[0].to_owned(), id(&r, 1))).or_default();
            v.0.push((f(&r, 7) - f(&r, 8).min(-1e-10)).abs());
            v.1 += usize::from(&r[9] == "true");
            v.2 += usize::from(&r[10] == "true");
            v.3 += usize::from(&r[9] == "true" && &r[10] == "true");
        }
    }
    for r in read(&format!("{OUT}/binary.csv"))? {
        let v = &a[&(r[0].to_owned(), id(&r, 1))];
        eq(avg(&v.0), f(&r, 5));
        eq(v.3 as f64 / v.1 as f64, f(&r, 12));
        eq(v.3 as f64 / v.2 as f64, f(&r, 13));
        ensure!(v.0.len() == id(&r, 4));
    }
    let mut check = Map::<_, [usize; 5]>::new();
    let mut truth = Map::new();
    for r in read(&format!("{OLD}/menus.csv"))? {
        let h = f(&r, 8);
        let c = 10f64.powf(f(&r, 6));
        let x = ((h - c) / ((1. - c) * h)).max(0.);
        eq(x, f(&r, 12));
        truth.insert((id(&r, 0), id(&r, 2)), x);
    }
    for r in read(&format!("{TR}/menus.csv"))? {
        let v = check
            .entry(r.iter().take(4).collect::<Vec<_>>().join("/"))
            .or_default();
        if !r[8].is_empty() {
            ensure!((truth[&(id(&r, 4), id(&r, 8))] >= 0.75) == (&r[9] == "true"));
        }
        for (i, b) in [
            !r[8].is_empty(),
            !r[8].is_empty() && &r[9] == "false",
            &r[9] == "true",
            &r[10] == "true",
            &r[11] == "true",
        ]
        .iter()
        .enumerate()
        {
            v[i] += usize::from(*b);
        }
    }
    for r in read(&format!("{OUT}/menus.csv"))? {
        let v = check[&r.iter().take(4).collect::<Vec<_>>().join("/")];
        for (i, u) in v.iter().enumerate() {
            ensure!(*u == id(&r, i + 5));
        }
    }
    for key in ["inside", "cold"] {
        let mut d = vec![];
        let mut r = vec![];
        for a in read(&format!("{OUT}/dissolution.csv"))? {
            if &a[2] == key {
                d.push(f(&a, 5).abs());
                r.push(f(&a, 6).abs());
            }
        }
        println!(
            "Dissolution {key} n={} T={} inverse={}",
            d.len(),
            avg(&d),
            avg(&r)
        );
    }
    let sd = read(&format!("{OUT}/replicates.csv"))?
        .iter()
        .map(|r| f(r, 4))
        .collect::<Vec<_>>();
    println!("Replicate SD median {}", median(sd));
    println!(
        "{} binary arms, {} decision arms and {} balance rows checked",
        a.len(),
        check.len(),
        truth.len()
    );
    Ok(())
}
fn main() -> Result<()> {
    pure()?;
    shots()?;
    binary()?;
    Ok(())
}
