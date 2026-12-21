use anyhow::{ensure, Result};
use csv::StringRecord as Row;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
const INPUT: &str = "data/processed/phase_2/final";
const TRACE: &str = "data/processed/phase_4bcd";
fn n(r: &Row, i: usize) -> usize {
    r[i].parse().unwrap()
}
fn f(r: &Row, i: usize) -> f64 {
    r[i].parse().unwrap()
}
fn rec(h: f64, c: f64) -> Option<f64> {
    (h > 0. && h < 1. && c > 0. && c < 1.).then(|| ((h - c) / (h * (1. - c))).max(0.))
}
fn menus() -> Result<()> {
    let mut all = Map::<usize, Vec<_>>::new();
    for r in csv::Reader::from_path(format!("{INPUT}/menus.csv"))?.records() {
        let r = r?;
        all.entry(n(&r, 0)).or_default().push(r);
    }
    let mut out = csv::Writer::from_path(format!("{TRACE}/checks.csv"))?;
    out.write_record(
        "menu,group,policy,budget,bias,pad,feasible,selected,valid,hit,regret,gross_regret,choice"
            .split(','),
    )?;
    let mut summary = csv::Writer::from_path("benchmarks/phase_4bcd/checks.csv")?;
    summary.write_record("policy,budget,bias,pad,menus,feasible,selected,failed,valid,hit,valid_recovery_regret,valid_gross_regret,checks".split(','))?;
    for policy in [
        "highest",
        "gross",
        "spread",
        "first",
        "random",
        "high_gross",
        "high_spread",
    ] {
        for k in 1..=2 {
            for (scenario, dh, dc) in [
                ("exact", 0., 0.),
                ("optimistic", 0.05, -0.05),
                ("adverse", -0.05, 0.05),
                ("common", 0.05, 0.05),
                ("half_cold", 0., -std::f64::consts::LOG10_2),
            ] {
                for pad in [0., 0.05] {
                    let mut sum = [0.; 7];
                    for (&id, menu) in &all {
                        let mut order = menu.clone();
                        let key = |r: &Row| match policy {
                            "gross" | "high_gross" => f(r, 9) / f(r, 13).max(1e-12),
                            "spread" | "high_spread" => -(f(r, 10) - f(r, 11)).abs(),
                            "first" => 0.,
                            "random" => (n(r, 2) as u64).wrapping_mul(11400714819323198485) as f64,
                            _ => -f(r, 13),
                        };
                        order.sort_by(|a, b| key(a).total_cmp(&key(b)));
                        if policy.starts_with("high_") {
                            let first = order
                                .iter()
                                .enumerate()
                                .min_by(|(_, a), (_, b)| {
                                    f(b, 13).total_cmp(&f(a, 13)).then(n(a, 2).cmp(&n(b, 2)))
                                })
                                .unwrap()
                                .0;
                            order[..=first].rotate_right(1);
                        }
                        let best = menu.iter().map(|r| f(r, 12)).fold(0., f64::max);
                        let gross = menu
                            .iter()
                            .filter(|r| f(r, 12) >= 0.75)
                            .map(|r| f(r, 9) / f(r, 12))
                            .fold(f64::INFINITY, f64::min);
                        let mut candidates = vec![];
                        for r in &order[..k] {
                            let h = f(r, 8);
                            let c = f(r, 6);
                            ensure!((rec(h, 10f64.powf(c)).unwrap() - f(r, 12)).abs() < 1e-9);
                            if h * 10f64.powf(dh + pad) >= 1. {
                                continue;
                            }
                            if let Some(y) = rec(h * 10f64.powf(dh - pad), 10f64.powf(c + dc + pad))
                            {
                                if y >= 0.75 {
                                    candidates.push((y, r))
                                }
                            }
                        }
                        let choice = candidates
                            .iter()
                            .rev()
                            .max_by(|x, y| x.0.total_cmp(&y.0))
                            .map(|z| z.1);
                        let feasible = best >= 0.75;
                        let selected = choice.is_some();
                        let valid = choice.is_some_and(|r| f(r, 12) >= 0.75);
                        let hit = choice.is_some_and(|r| f(r, 12) == best);
                        let regret = choice.filter(|_| valid).map(|r| best - f(r, 12));
                        let cost = choice.filter(|_| valid).map(|r| f(r, 9) / f(r, 12) - gross);
                        out.serialize((
                            id,
                            n(&menu[0], 1),
                            policy,
                            k,
                            scenario,
                            pad,
                            feasible,
                            selected,
                            valid,
                            hit,
                            regret,
                            cost,
                            choice.map(|r| n(r, 2)),
                        ))?;
                        for (s, x) in sum.iter_mut().zip([
                            f64::from(feasible),
                            f64::from(selected),
                            f64::from(selected && !valid),
                            f64::from(valid),
                            f64::from(hit),
                            regret.unwrap_or(0.),
                            cost.unwrap_or(0.),
                        ]) {
                            *s += x
                        }
                    }
                    sum[5] /= sum[3];
                    sum[6] /= sum[3];
                    summary.serialize((policy, k, scenario, pad, all.len(), sum, k * all.len()))?;
                }
            }
        }
    }
    summary.flush()?;
    out.flush()?;
    Ok(())
}
// Natural cubic spline in the solute-free fraction, or linear segments.
fn profile(a: &[(f64, f64)], x: f64, smooth: bool) -> f64 {
    let last = a.len() - 1;
    let mut rhs = vec![0.; a.len()];
    let mut c = rhs.clone();
    if smooth {
        for i in 1..last {
            let l = a[i].0 - a[i - 1].0;
            let h = a[i + 1].0 - a[i].0;
            let d = 2. * (l + h) - l * c[i - 1];
            rhs[i] =
                (6. * ((a[i + 1].1 - a[i].1) / h - (a[i].1 - a[i - 1].1) / l) - l * rhs[i - 1]) / d;
            c[i] = h / d;
        }
        for i in (1..last).rev() {
            rhs[i] -= c[i] * rhs[i + 1];
        }
    }
    let j = a.partition_point(|t| t.0 < x).clamp(1, last);
    let h = a[j].0 - a[j - 1].0;
    let u = (x - a[j - 1].0) / h;
    let v = 1. - u;
    v * a[j - 1].1
        + u * a[j].1
        + h * h / 6. * ((v * v * v - v) * rhs[j - 1] + (u * u * u - u) * rhs[j])
}
fn mixture() -> Result<()> {
    let mut sweeps = Map::<(String, usize), Vec<Row>>::new();
    for r in csv::Reader::from_path(format!("{INPUT}/mixtures.csv"))?.records() {
        let r = r?;
        if &r[4] == "false" && matches!(&r[0], "mass_linear_log" | "mole_linear_log") {
            sweeps
                .entry((r[0][..4].to_owned(), n(&r, 2)))
                .or_default()
                .push(r);
        }
    }
    let mut out = csv::Writer::from_path(format!("{TRACE}/profiles.csv"))?;
    out.write_record("basis,sweep,group,k,method,id,z,a,b,y,raw,anchors".split(','))?;
    let mut summary = csv::Writer::from_path("benchmarks/phase_4bcd/profiles.csv")?;
    summary.write_record("basis,k,method,sweeps,groups,rows,mae,rmse,tp,fp,positive,negative,invalid,peak_position_mae,peak_height_mae,hit".split(','))?;
    for basis in ["mass", "mole"] {
        for k in 0..=3 {
            for arm in ["segments", "spline", "excess"] {
                if arm == "excess" && k != 1 {
                    continue;
                }
                let mut s = [0.; 10];
                let mut count = 0;
                let mut groups = Set::new();
                let mut total = 0;
                for ((label, id), v) in &sweeps {
                    if label != basis || v.len() <= k {
                        continue;
                    }
                    let a = f(&v[0], 6);
                    let b = f(&v[0], 7);
                    let mut chosen = Set::new();
                    for j in 1..=k {
                        let z = j as f64 / (k + 1) as f64;
                        let r = v
                            .iter()
                            .filter(|r| !chosen.contains(&n(r, 1)))
                            .min_by(|x, y| (f(x, 5) - z).abs().total_cmp(&(f(y, 5) - z).abs()))
                            .unwrap();
                        chosen.insert(n(r, 1));
                    }
                    let anchor = chosen
                        .iter()
                        .map(|i| i.to_string())
                        .collect::<Vec<_>>()
                        .join("|");
                    let mut pts = vec![(0., b), (1., a)];
                    pts.extend(
                        v.iter()
                            .filter(|r| chosen.contains(&n(r, 1)))
                            .map(|r| (f(r, 5), f(r, 8))),
                    );
                    pts.sort_by(|x, y| x.0.total_cmp(&y.0));
                    ensure!(pts.windows(2).all(|w| w[0].0 < w[1].0));
                    let mut peaks = pts.iter().map(|&(z, y)| (z, y, y)).collect::<Vec<_>>();
                    for r in v {
                        if chosen.contains(&n(r, 1)) {
                            continue;
                        }
                        let z = f(r, 5);
                        let y = f(r, 8);
                        let line = |t: f64| b + (a - b) * t;
                        let raw = if arm == "excess" {
                            let (w, u) = pts[1];
                            line(z) + (u - line(w)) * z * (1. - z) / (w * (1. - w))
                        } else {
                            profile(&pts, z, arm == "spline")
                        };
                        ensure!(raw.is_finite() && (line(z) - f(r, 9)).abs() < 1e-9);
                        let p = raw.min(-1e-10);
                        let yes = y > a.max(b) + 0.1;
                        let flag = p > a.max(b) + 0.1;
                        groups.insert(n(r, 3));
                        count += 1;
                        for (i, value) in [
                            (p - y).abs(),
                            (p - y).powi(2),
                            f64::from(yes && flag),
                            f64::from(!yes && flag),
                            f64::from(yes),
                            f64::from(!yes),
                            f64::from(raw >= 0.),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            s[i] += value
                        }
                        peaks.push((z, y, p));
                        out.serialize((
                            basis,
                            id,
                            n(r, 3),
                            k,
                            arm,
                            n(r, 1),
                            z,
                            a,
                            b,
                            y,
                            raw,
                            &anchor,
                        ))?;
                    }
                    let top = peaks.iter().max_by(|x, y| x.1.total_cmp(&y.1)).unwrap();
                    let pred = peaks.iter().max_by(|x, y| x.2.total_cmp(&y.2)).unwrap();
                    s[7] += (top.0 - pred.0).abs();
                    s[8] += (top.1 - pred.2).abs();
                    s[9] += f64::from(top.1 == pred.1);
                    total += 1;
                }
                s[0] /= count as f64;
                s[1] = (s[1] / count as f64).sqrt();
                s[7] /= total as f64;
                s[8] /= total as f64;
                s[9] /= total as f64;
                summary.serialize((basis, k, arm, total, groups.len(), count, s))?;
            }
        }
    }
    out.flush()?;
    summary.flush()?;
    Ok(())
}
fn main() -> Result<()> {
    menus()?;
    mixture()
}
#[test]
fn reflected_and_exact() {
    let a = [(0., -2.), (0.2, -1.), (0.63, -1.6), (1., -1.8)];
    let b = a
        .iter()
        .rev()
        .map(|&(x, y)| (1. - x, y))
        .collect::<Vec<_>>();
    for mode in [false, true] {
        for &(x, y) in &a {
            assert!((profile(&a, x, mode) - y).abs() < 1e-12);
        }
        for i in 0..=100 {
            let x = i as f64 / 100.;
            assert!((profile(&a, x, mode) - profile(&b, 1. - x, mode)).abs() < 1e-12);
        }
    }
}
