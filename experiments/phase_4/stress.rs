use csv::{StringRecord as Row, Writer};
use solventiq_crystallization::cooling;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
type Error = Box<dyn std::error::Error>;
fn f(r: &Row, i: usize) -> f64 {
    r[i].parse().unwrap()
}
fn n(r: &Row, i: usize) -> usize {
    r[i].parse().unwrap()
}
fn ci(v: &[[usize; 4]]) -> [f64; 4] {
    let mut s = 495193u64;
    let mut fail = vec![];
    let mut retain = vec![];
    for _ in 0..2000 {
        let mut c = [0; 4];
        for _ in v {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            let r = v[(s >> 32) as usize % v.len()];
            for i in 0..4 {
                c[i] += r[i]
            }
        }
        fail.push(c[0] as f64 / c[1] as f64);
        retain.push(c[2] as f64 / c[3] as f64)
    }
    fail.sort_by(f64::total_cmp);
    retain.sort_by(f64::total_cmp);
    [fail[49], fail[1949], retain[49], retain[1949]]
}
fn stress(dir: &str) -> Result<(), Error> {
    let mut menus = Map::<usize, Vec<Row>>::new();
    for r in csv::Reader::from_path("data/processed/phase_2/final/menus.csv")?.records() {
        let r = r?;
        menus.entry(n(&r, 0)).or_default().push(r);
    }
    let mut out = Writer::from_path(format!("{dir}/robustness.csv"))?;
    out.write_record("scenario,groups,failed,selected,valid,feasible,lost,failure_low,failure_high,retention_low,retention_high".split(','))?;
    for mode in [
        "exact",
        "cold_up",
        "cold_down",
        "hot_up",
        "common_up",
        "adverse",
        "optimistic",
        "alternating",
        "triplicate",
        "missing",
        "conversion",
        "temperature",
        "box_exact",
        "box_optimistic",
    ] {
        let mut groups = Map::<usize, [usize; 4]>::new();
        for menu in menus.values() {
            let r = menu
                .iter()
                .rev()
                .max_by(|a, b| f(a, 13).total_cmp(&f(b, 13)))
                .unwrap();
            let feasible = menu.iter().any(|r| f(r, 12) >= 0.75);
            let valid = f(r, 12) >= 0.75;
            let parity = if n(r, 2).is_multiple_of(2) {
                0.05
            } else {
                -0.05
            };
            let hot = f(r, 8);
            let (dc, dh) = match mode {
                "cold_up" => (0.05, 0.),
                "cold_down" => (-0.05, 0.),
                "hot_up" => (0., 0.05),
                "common_up" => (0.05, 0.05),
                "adverse" => (0.05, -0.05),
                "optimistic" | "box_optimistic" => (-0.05, 0.05),
                "alternating" => (parity, 0.),
                "triplicate" => (parity / 3., 0.),
                "conversion" => (0.5f64.log10(), 0.),
                "temperature" => (-2. * (hot.log10() - f(r, 7)) / (f(r, 5) - f(r, 4)), 0.),
                _ => (0., 0.),
            };
            let pad = if mode.starts_with("box") { 0.05 } else { 0. };
            let observed = hot * 10f64.powf(dh - pad);
            let cold = 10f64.powf(f(r, 6) + dc + pad);
            let selected = !(mode == "missing" && n(r, 2).is_multiple_of(5))
                && hot * 10f64.powf(dh + pad) < 1.
                && 10f64.powf(f(r, 6) + dc) < 1.
                && observed < 1.
                && cold < 1.
                && cooling(observed, cold, 1., 1.)?.recovery >= 0.75;
            let count = groups.entry(n(r, 1)).or_default();
            for (i, b) in [selected && !valid, selected, selected && valid, feasible]
                .into_iter()
                .enumerate()
            {
                count[i] += b as usize
            }
        }
        let v: Vec<_> = groups.into_values().collect();
        let sum = |i: usize| v.iter().map(|r| r[i]).sum::<usize>();
        let [a, b, c, d] = ci(&v);
        out.serialize((
            mode,
            v.len(),
            sum(0),
            sum(1),
            sum(2),
            sum(3),
            sum(3) - sum(2),
            a,
            b,
            c,
            d,
        ))?
    }
    Ok(())
}
#[derive(Default)]
struct Width {
    covered: Map<usize, bool>,
    panels: usize,
    width: f64,
    error: f64,
    miss: usize,
}
fn panels(dir: &str) -> Result<(), Error> {
    let mut all = Map::<(usize, String, usize), Vec<Row>>::new();
    let mut cal = Map::<usize, Map<usize, f64>>::new();
    let mut fixed = Set::new();
    for r in csv::Reader::from_path("data/processed/phase_3/panels.csv")?.records() {
        let r = r?;
        if &r[0] != "3" || !matches!(&r[3], "gp" | "offset" | "weighted" | "affine" | "nearest") {
            continue;
        }
        let k = n(&r, 2);
        let id = n(&r, 1);
        if &r[5] == "true" {
            if &r[3] == "gp" {
                let z = (f(&r, 8) - f(&r, 10)).abs() / f(&r, 11);
                let x = cal.entry(k).or_default().entry(n(&r, 4)).or_default();
                *x = x.max(z)
            }
            continue;
        }
        if k == 10 {
            fixed.insert(id);
        }
        all.entry((k, r[3].to_owned(), id)).or_default().push(r);
    }
    let mut out = Writer::from_path(format!("{dir}/conditioning.csv"))?;
    out.write_record("k,method,panels,groups,mae,hit,regret,shortlist_retained,size,near_ties,near_hit,other_hit".split(','))?;
    let mut w = Writer::from_path(format!("{dir}/width.csv"))?;
    w.write_record(
        "k,stratum,cal_groups,radius,panels,groups,covered_groups,width,mae,missed_top".split(','),
    )?;
    for k in [0, 1, 2, 3, 5, 10] {
        let v: Vec<_> = cal[&k].values().copied().collect();
        let radius = solventiq_uncertainty::upper(&v, 0.9)?;
        let mut strata = Map::<&str, Width>::new();
        for method in ["gp", "offset", "weighted", "affine", "nearest"] {
            let mut counts = [0.; 8];
            let mut groups = Set::new();
            for &id in &fixed {
                let p = &all[&(k, method.to_string(), id)];
                let base = &all[&(k, "gp".into(), id)];
                assert_eq!(p.len(), 3);
                groups.insert(n(&p[0], 4));
                let refs: Set<_> = p[0][7].split('|').filter(|x| !x.is_empty()).collect();
                assert_eq!(refs.len(), k);
                for (a, b) in p.iter().zip(base) {
                    for i in [4, 6, 7, 8] {
                        assert_eq!(a[i], b[i])
                    }
                    assert!(!refs.contains(&a[6]));
                }
                let mut truth: Vec<_> = p.iter().map(|r| f(r, 8)).collect();
                truth.sort_by(f64::total_cmp);
                let top = truth[2];
                let close = top - truth[1] <= 0.1;
                let best = p
                    .iter()
                    .rev()
                    .max_by(|a, b| f(a, 10).total_cmp(&f(b, 10)))
                    .unwrap();
                let hit = top == f(best, 8);
                let short: Vec<_> = p
                    .iter()
                    .filter(|a| f(best, 10) - f(a, 10) <= 0.10)
                    .collect();
                let mae = p.iter().map(|r| (f(r, 8) - f(r, 10)).abs()).sum::<f64>() / 3.;
                for (i, z) in [
                    mae,
                    f64::from(hit),
                    top - f(best, 8),
                    f64::from(short.iter().any(|a| f(a, 8) == top)),
                    short.len() as f64,
                    f64::from(close),
                    f64::from(hit && close),
                    f64::from(hit && !close),
                ]
                .iter()
                .enumerate()
                {
                    counts[i] += z
                }
                if method == "gp" {
                    let accept = p.iter().all(|r| 2. * radius * f(r, 11) <= 1.);
                    for s in [
                        "all",
                        if accept { "accepted" } else { "rejected" },
                        if &p[0][12] == "true" {
                            "novel"
                        } else {
                            "known"
                        },
                    ] {
                        let m = strata.entry(s).or_default();
                        m.panels += 1;
                        m.error += mae;
                        m.miss += usize::from(!hit);
                        for r in p {
                            let e = radius * f(r, 11);
                            m.width += 2. * e / 3.;
                            *m.covered.entry(n(r, 4)).or_insert(true) &=
                                (f(r, 8) - f(r, 10)).abs() <= e
                        }
                    }
                }
            }
            let l = fixed.len() as f64;
            let [e, h, r, t, z, q, nh, oh] = counts;
            out.serialize((
                k,
                method,
                l,
                groups.len(),
                e / l,
                h / l,
                r / l,
                t / l,
                z / l,
                q,
                nh / q,
                oh / (l - q),
            ))?;
        }
        for (s, m) in strata {
            w.serialize((
                k,
                s,
                v.len(),
                radius,
                m.panels,
                m.covered.len(),
                m.covered.values().filter(|v| **v).count(),
                m.width / m.panels as f64,
                m.error / m.panels as f64,
                m.miss,
            ))?
        }
    }
    Ok(())
}
fn main() -> Result<(), Error> {
    let dir = std::env::args().nth(1).unwrap();
    stress(&dir)?;
    panels(&dir)
}
