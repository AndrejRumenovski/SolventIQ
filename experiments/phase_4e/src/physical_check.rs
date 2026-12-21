//! Independent equilibrium equation evaluation at the archived answers.
//! Uses logarithmic iteration and the unreduced Staverman–Guggenheim form.
use super::*;
use rayon::prelude::*;
fn residual(a: &[f64], b: &[f64], frac: f64, t: f64, p: &[f64]) -> Result<f64> {
    let area = frac * a[0] + (1. - frac) * b[0];
    let vol = frac * a[1] + (1. - frac) * b[1];
    let l = |s: &[f64]| 4. * s[1] / 66.69 - 5. * s[0] / 79.53 + 1.;
    let phi = a[1] / vol;
    let size = phi.ln() + 5. * a[0] / 79.53 * (a[0] / area / phi).ln() + l(a)
        - phi * (l(a) * frac + l(b) * (1. - frac));
    let mut delta = vec![];
    let index = (0..153)
        .filter(|&i| a[2 + i] > 0. || b[2 + i] > 0.)
        .collect::<Vec<_>>();
    let charge = |i: usize| (i as i32 % 51 - 25) as f64;
    for &i in &index {
        let mut row = vec![];
        for &j in &index {
            let (s, u) = (charge(i), charge(j));
            let c = if i >= 51 && j >= 51 && s.signum() != u.signum() && s * u != 0. {
                p[i / 51 + j / 51]
            } else {
                0.
            };
            let en = (p[0] + p[1] / t / t) * (s + u) * (s + u) - c * (s - u) * (s - u);
            row.push((-en * 0.004184 / (8.31446261815324 * t)).exp());
        }
        delta.push(row);
    }
    let mut result = size;
    for pure in [true, false] {
        let weight = index
            .iter()
            .map(|i| {
                if pure {
                    a[2 + i]
                } else {
                    (b[0] * (1. - frac) * b[2 + i] + a[0] * frac * a[2 + i]) / area
                }
            })
            .collect::<Vec<_>>();
        let mut log = vec![0.0_f64; index.len()];
        let mut done = false;
        for _ in 0..4000 {
            let m: Vec<_> = log.iter().zip(&weight).map(|(z, w)| z.exp() * w).collect();
            let mut mx = 0f64;
            for (v, row) in log.iter_mut().zip(&delta) {
                let diff = -row.iter().zip(&m).map(|(x, y)| x * y).sum::<f64>().ln() - *v;
                ensure!(diff.is_finite());
                mx = mx.max(diff.abs());
                *v += 0.4 * diff;
            }
            if mx < 1e-11 {
                done = true;
                break;
            }
        }
        ensure!(done);
        result += if pure { -1. } else { 1. } * a[0] / 7.25
            * index
                .iter()
                .zip(log)
                .map(|(i, v)| a[2 + i] * v)
                .sum::<f64>();
    }
    Ok(result)
}
pub fn run(d: Data) -> Result<()> {
    let lookup = d.pure.iter().map(|r| (r.n, r)).collect::<Map<_, _>>();
    let surfaces: Map<String, Vec<f64>> =
        serde_json::from_slice(&fs::read(format!("{TRACE}/profiles.json"))?)?;
    let params = serde_json::from_slice::<serde_json::Value>(&fs::read(
        "data/raw/phase_2/20672192/sequential_final_params.json",
    )?)?;
    let table = rows(&format!("{TRACE}/equilibrium.csv"))?;
    for s in rows(&format!("{OUT}/equilibrium.csv"))? {
        let p = ["A_ES", "B_ES", "c_OH_OH", "c_OH_OT", "c_OT_OT"]
            .map(|k| params[&s[0]][k].as_f64().unwrap());
        let rows = table
            .par_iter()
            .filter(|r| r[0] == s[0])
            .map(|r| -> Result<_> {
                let u = lookup[&r[1].parse::<usize>()?];
                ensure!(u.fold == 0 && u.group == r[2].parse::<usize>()?);
                let z = r[6].parse::<f64>()?;
                let x = 10f64.powf(z);
                let tm = u.thermal[0];
                let heat = 1000. * u.thermal[1];
                let ideal = -heat / 8.31446261815324 * (u.t.recip() - tm.recip());
                let v = residual(
                    &surfaces[&d.mol[u.s].key],
                    &surfaces[&d.mol[u.b].key],
                    x,
                    u.t,
                    &p,
                )?;
                let err = (x.ln() + v - ideal).abs();
                ensure!(
                    err < 1e-7 && x > 0. && x < 1.,
                    "row {} residual {}",
                    u.n,
                    err
                );
                Ok((err, (z - u.y).abs()))
            })
            .collect::<Result<Vec<_>>>()?;
        let mae = rows.iter().map(|v| v.1).sum::<f64>() / rows.len() as f64;
        ensure!(rows.len() == s[3].parse::<usize>()? && (mae - s[7].parse::<f64>()?).abs() < 1e-10);
        println!(
            "{} n={} MAE={} max |ln mismatch|={:e}",
            &s[0],
            rows.len(),
            mae,
            rows.iter().map(|v| v.0).fold(0., f64::max)
        );
    }
    Ok(())
}
