//! COSMO-SAC 2010 research diagnostic. See Bell et al., equations 31–35.
//! ln gamma is with respect to pure subcooled liquid. No dispersion extension.
use super::*;
use rayon::prelude::*;
use std::f64::consts::LN_10;
#[derive(Clone, Copy)]
struct Params([f64; 5]);
fn factors(p: &[f64], w: &[f64], limit: usize) -> Option<Vec<f64>> {
    let n = p.len();
    let mut a = vec![1.; n];
    let mut b = a.clone();
    for _ in 0..limit {
        let mut worst = 0f64;
        for (i, row) in w.chunks_exact(n).enumerate() {
            let z: f64 = row
                .iter()
                .zip(&a)
                .zip(p)
                .map(|((&t, &g), &v)| t * g * v)
                .sum();
            if !(z > 0. && z.is_finite()) {
                return None;
            }
            worst = worst.max((a[i] * z - 1.).abs());
            b[i] = 0.5 * (a[i] + 1. / z);
        }
        if worst < 1e-10 {
            return Some(a);
        }
        std::mem::swap(&mut a, &mut b);
    }
    None
}
fn activity(a: &[f64], b: &[f64], t: f64, x: f64, params: Params) -> Option<f64> {
    if !(t > 0. && t.is_finite() && (0.0..=1.).contains(&x))
        || [a, b].iter().any(|r| {
            r.len() != 155
                || r[0] <= 0.
                || r[1] <= 0.
                || r.iter().any(|&v| !v.is_finite() || v < 0.)
                || (r[2..].iter().sum::<f64>() - 1.).abs() > 1e-8
        })
    {
        return None;
    }
    let bins = (0..153)
        .filter(|&k| a[2 + k] + b[2 + k] > 0.)
        .collect::<Vec<_>>();
    let s = |i: usize| (i % 51) as f64 * 0.001 - 0.025;
    let [c, d, oh, cross, ot] = params.0;
    let mut w = Vec::with_capacity(bins.len().pow(2));
    for &i in &bins {
        for &j in &bins {
            let (u, v) = (s(i), s(j));
            let h = if u * v < 0. {
                match (i / 51, j / 51) {
                    (1, 1) => oh,
                    (1, 2) | (2, 1) => cross,
                    (2, 2) => ot,
                    _ => 0.,
                }
            } else {
                0.
            };
            let e = (c + d / t.powi(2)) * (u + v).powi(2) - h * (u - v).powi(2);
            w.push((-e * 4184. / (8.31446261815324 * t)).exp());
        }
    }
    let area = x * a[0] + (1. - x) * b[0];
    let vol = x * a[1] + (1. - x) * b[1];
    let p = bins.iter().map(|k| a[2 + k]).collect::<Vec<_>>();
    let mix = bins
        .iter()
        .map(|k| (x * a[0] * a[2 + k] + (1. - x) * b[0] * b[2 + k]) / area)
        .collect::<Vec<_>>();
    let pure = factors(&p, &w, 2000)?;
    let g = factors(&mix, &w, 2000)?;
    let res = a[0] / 7.25
        * p.iter()
            .enumerate()
            .map(|(i, v)| v * (g[i] / pure[i]).ln())
            .sum::<f64>();
    let phi = a[1] / vol;
    let ratio = phi * area / a[0];
    let comb = phi.ln() + 1. - phi - 5. * a[0] / 79.53 * (ratio.ln() + 1. - ratio);
    let result = res + comb;
    result.is_finite().then_some(result)
}
pub fn run(d: &Data) -> Result<()> {
    let profiles: Map<String, Vec<f64>> =
        serde_json::from_slice(&fs::read(format!("{TRACE}/profiles.json"))?)?;
    let cfg: serde_json::Value = serde_json::from_slice(&fs::read(
        "data/raw/phase_2/20672192/sequential_final_params.json",
    )?)?;
    let mut w = csv::Writer::from_path(format!("{OUT}/cosmo.csv"))?;
    w.write_record("coefficients,population,n,groups,failed_iteration_or_domain,invalid_x,accepted,ideal_mae_accepted,dilute_mae_accepted,ideal_mismatch,corrected_mismatch".split(','))?;
    let mut tr = csv::Writer::from_path(format!("{TRACE}/cosmo.csv"))?;
    tr.write_record(
        "params,id,group,fold,observed,ideal,dilute,log10_gamma_at_observed".split(','),
    )?;
    for tag in ["hsieh_defaults", "final_params"] {
        let p = Params(
            ["A_ES", "B_ES", "c_OH_OH", "c_OH_OT", "c_OT_OT"]
                .map(|n| cfg[tag][n].as_f64().unwrap()),
        );
        for (name, l, h) in [
            ("training", 2, 4),
            ("calibration", 1, 1),
            ("historical", 0, 0),
        ] {
            let rows = d
                .pure
                .iter()
                .filter(|r| (l..=h).contains(&r.fold))
                .filter_map(|r| {
                    Some((
                        r,
                        r.ideal?,
                        profiles.get(&d.mol[r.s].key)?,
                        profiles.get(&d.mol[r.b].key)?,
                    ))
                })
                .collect::<Vec<_>>();
            let results = rows
                .par_iter()
                .map(|(r, y, a, b)| {
                    Some((
                        y - activity(a, b, r.t, 0., p)? / LN_10,
                        activity(a, b, r.t, 10f64.powf(r.y), p)? / LN_10,
                    ))
                })
                .collect::<Vec<_>>();
            let mut groups = Set::new();
            let mut failed = 0;
            let mut bad = 0;
            let mut m = [0.; 4];
            let n = rows.len();
            for ((r, y, _, _), v) in rows.into_iter().zip(results) {
                groups.insert(r.group);
                let Some((z, g)) = v else {
                    failed += 1;
                    continue;
                };
                tr.serialize((tag, r.n, r.group, r.fold, r.y, y, z, g))?;
                m[2] += (r.y - y).abs();
                m[3] += (r.y + g - y).abs();
                if !(z < 0. && 10f64.powf(z) > 0.) {
                    bad += 1;
                    continue;
                }
                m[0] += (r.y - y).abs();
                m[1] += (r.y - z).abs();
            }
            let valid = n - failed - bad;
            let ratio = |v: f64, k: usize| (k > 0).then(|| v / k as f64);
            w.serialize((
                tag,
                name,
                n,
                groups.len(),
                failed,
                bad,
                valid,
                ratio(m[0], valid),
                ratio(m[1], valid),
                ratio(m[2], n - failed),
                ratio(m[3], n - failed),
            ))?;
        }
    }
    tr.flush()?;
    Ok(w.flush()?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn analytic_two_surfaces() {
        let mut a = vec![0.; 155];
        a[0] = 72.5;
        a[1] = 80.;
        a[2 + 51 + 35] = 1.;
        let mut b = a.clone();
        b[2 + 51 + 35] = 0.;
        b[2 + 102 + 15] = 1.;
        let p = Params([6000., 0., 1000., 2000., 3000.]);
        let r = 8.31446261815324 * 300. / 4184.;
        // Pure single-bin fixed point ln G = W_ii/(2RT); at x=0 ln G_i = W_ij/RT - ln G_j.
        let expected = 10. * (-0.8 - 2.4) / r;
        assert!((activity(&a, &b, 300., 0., p).unwrap() - expected).abs() < 1e-8);
        assert!(activity(&a, &b, 300., 1., p).unwrap().abs() < 1e-12);
        assert!((activity(&b, &a, 300., 0., p).unwrap() - expected).abs() < 1e-8);
        assert!(activity(&a, &a, 300., 0.3, p).unwrap().abs() < 1e-12);
        assert!(activity(&a, &b, -1., 0., p).is_none());
        assert!(factors(&[1.], &[0.2], 1).is_none());
    }
}

fn root(ideal: f64, gamma: impl Fn(f64) -> Option<f64>) -> Option<f64> {
    let f = |y: f64| Some(y + gamma(10f64.powf(y))? / LN_10 - ideal);
    let (mut l, mut h) = (-14., (1. - 1e-12_f64).log10());
    if !(f(l)? <= 0. && f(h)? >= 0.) {
        return None;
    }
    for _ in 0..45 {
        let m = (l + h) * 0.5;
        let err = f(m)?;
        if err.abs() <= 1e-10 {
            return Some(m);
        }
        if err > 0. {
            h = m
        } else {
            l = m
        }
    }
    let m = (l + h) * 0.5;
    (f(m)?.abs() < 1e-8).then_some(m)
}
pub fn solve(d: Data) -> Result<()> {
    let profiles: Map<String, Vec<f64>> =
        serde_json::from_slice(&fs::read(format!("{TRACE}/profiles.json"))?)?;
    let cfg: serde_json::Value = serde_json::from_slice(&fs::read(
        "data/raw/phase_2/20672192/sequential_final_params.json",
    )?)?;
    let mut w = csv::Writer::from_path(format!("{OUT}/equilibrium.csv"))?;
    w.write_record("coefficients,n,groups,accepted,failed,ideal_mae,joint_mae,root_mae,delta_ideal,lo_ideal,hi_ideal,delta_joint,lo_joint,hi_joint".split(','))?;
    let mut tr = csv::Writer::from_path(format!("{TRACE}/equilibrium.csv"))?;
    tr.write_record("params,id,group,observed,ideal,joint,root".split(','))?;
    let priors = eval::read()?;
    for tag in ["hsieh_defaults", "final_params"] {
        let p = Params(
            ["A_ES", "B_ES", "c_OH_OH", "c_OH_OT", "c_OT_OT"]
                .map(|n| cfg[tag][n].as_f64().unwrap()),
        );
        let rows = d
            .pure
            .iter()
            .filter(|r| r.fold == 0)
            .filter_map(|r| {
                Some((
                    r,
                    r.ideal?,
                    profiles.get(&d.mol[r.s].key)?,
                    profiles.get(&d.mol[r.b].key)?,
                ))
            })
            .collect::<Vec<_>>();
        let roots = rows
            .par_iter()
            .map(|(r, y, a, b)| root(*y, |x| activity(a, b, r.t, x, p)))
            .collect::<Vec<_>>();
        let mut groups = Set::new();
        let (mut di, mut dj, mut m) = (vec![], vec![], [0.; 3]);
        let n = rows.len();
        for ((r, y, _, _), v) in rows.into_iter().zip(roots) {
            let j = priors["dsc_joint"][&r.n].0;
            tr.serialize((tag, r.n, r.group, r.y, y, j, v))?;
            let Some(z) = v else { continue };
            groups.insert(r.group);
            let (a, b, c) = ((r.y - y).abs(), (r.y - j).abs(), (r.y - z).abs());
            di.push((r.group, c - a, 1.));
            dj.push((r.group, c - b, 1.));
            m[0] += a;
            m[1] += b;
            m[2] += c;
        }
        let k = di.len();
        ensure!(k > 0);
        let [a, b, c] = m.map(|v| v / k as f64);
        let [e, f, g] = eval::ci(&di);
        let [h, i, j] = eval::ci(&dj);
        w.serialize((tag, n, groups.len(), k, n - k, a, b, c, e, f, g, h, i, j))?;
    }
    tr.flush()?;
    Ok(w.flush()?)
}
#[test]
fn root_checks() {
    assert!((root(-3., |_| Some(2f64.ln())).unwrap() + 3. + 2f64.log10()).abs() < 1e-9);
    assert!(root(-20., |_| Some(0.)).is_none());
    assert!(root(-3., |_| None).is_none());
}
