//! Research-only regression. The forward pass is shared with the reload test.
use super::*;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::time::Instant;
const H: usize = 32;
const E: usize = 20;
#[derive(Clone)]
pub struct Ex {
    pub id: usize,
    pub g: usize,
    pub panel: (usize, u64),
    pub fold: u8,
    pub x: Vec<f64>,
    pub y: f64,
    pub base: f64,
    pub gain: f64,
}
#[derive(Serialize, Deserialize)]
struct Network {
    schema: String,
    arm: String,
    seed: u64,
    mu: Vec<f64>,
    sd: Vec<f64>,
    w: Vec<f64>,
}
fn draw(s: &mut u64) -> f64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*s >> 11) as f64 / (1u64 << 53) as f64
}
impl Network {
    fn init(t: &[Ex], arm: &str, seed: u64) -> Self {
        let n = t.len() as f64;
        let m = t[0].x.len();
        let mut mu = vec![0.; m];
        let mut sd = mu.clone();
        for a in t {
            for (i, &x) in a.x.iter().enumerate() {
                mu[i] += x / n;
                sd[i] += x * x / n;
            }
        }
        for (s, u) in sd.iter_mut().zip(&mu) {
            *s = (*s - u * u).max(1e-10).sqrt();
        }
        let mut rng = seed;
        let w = (0..(m + 2) * H + 1)
            .map(|_| (draw(&mut rng) - 0.5) * (6. / (m + H) as f64).sqrt())
            .collect();
        Self {
            schema: "ef1/32".into(),
            arm: arm.into(),
            seed,
            mu,
            sd,
            w,
        }
    }
    fn input(&self, a: &Ex) -> Vec<f64> {
        a.x.iter()
            .enumerate()
            .map(|(i, x)| ((x - self.mu[i]) / self.sd[i]).clamp(-6., 6.))
            .chain([1.])
            .collect()
    }
    fn forward(&self, x: &[f64]) -> ([f64; H], f64) {
        let mut h = [0.; H];
        for (&v, w) in x.iter().zip(self.w.chunks_exact(H)) {
            for (a, b) in h.iter_mut().zip(w) {
                *a += v * b;
            }
        }
        let mut p = *self.w.last().unwrap();
        for (a, b) in h.iter_mut().zip(&self.w[H * x.len()..]) {
            *a = a.tanh();
            p += *a * b;
        }
        (h, p)
    }
    fn prediction(&self, a: &Ex) -> f64 {
        a.base + a.gain * self.forward(&self.input(a)).1
    }
    fn backward(&self, x: &[f64], mut h: [f64; H], e: f64, g: &mut [f64]) {
        *g.last_mut().unwrap() += e;
        for (i, v) in h.iter_mut().enumerate() {
            let j = H * x.len() + i;
            g[j] += e * *v;
            *v = e * self.w[j] * (1. - *v * *v);
        }
        for (&v, w) in x.iter().zip(g.chunks_exact_mut(H)) {
            for (a, b) in w.iter_mut().zip(h.iter()) {
                *a += v * b;
            }
        }
    }
}
fn loss(e: f64, arm: &str) -> f64 {
    match arm {
        "mse" | "plain" => e,
        "l1" => e.signum(),
        _ => e.clamp(-0.45, 0.45),
    }
}
fn fit(t: &[Ex], v: &[Ex], arm: &str, seed: u64, stage: &str) -> Result<Vec<f64>> {
    let start = Instant::now();
    let mut model = Network::init(t, arm, seed);
    let x = t.iter().map(|a| model.input(a)).collect::<Vec<_>>();
    let mut panels = Map::<_, Vec<usize>>::new();
    let mut groups = Map::<_, usize>::new();
    for (i, a) in t.iter().enumerate() {
        panels.entry(a.panel).or_default().push(i);
        *groups.entry(a.g).or_default() += 1;
    }
    let mut order = panels.into_values().collect::<Vec<_>>();
    let mut rng = seed;
    let n = model.w.len();
    let mut g = vec![0.; n];
    let mut m = g.clone();
    let mut s = g.clone();
    let prefix = format!("{stage}-{arm}-{seed}");
    let mut curve = csv::Writer::from_path(format!("{OUT}/{prefix}.csv"))?;
    curve.write_record(["epoch", "online_train_mae", "development_mae"])?;
    let mut step = 0_i32;
    for epoch in 0..E {
        for i in (1..order.len()).rev() {
            let j = (draw(&mut rng) * (i + 1) as f64) as usize;
            order.swap(i, j);
        }
        let mut mae = 0.;
        for batch in order.chunks(24) {
            let mut k = 0;
            g.fill(0.);
            for ids in batch {
                let mut work = Vec::with_capacity(ids.len());
                let mut mean = 0.;
                for &i in ids {
                    let (h, p) = model.forward(&x[i]);
                    let e = t[i].base + t[i].gain * p - t[i].y;
                    mae += e.abs();
                    mean += e;
                    work.push((i, h, e));
                }
                mean /= ids.len() as f64;
                for &(i, h, e) in &work {
                    let mut grad = loss(e, arm);
                    if arm == "contrast" {
                        grad += 3. * (e - mean);
                    }
                    if arm == "balanced" {
                        grad *= (100. / groups[&t[i].g] as f64).sqrt();
                    }
                    if arm == "rank" {
                        for &(j, _, f) in &work {
                            let dy = t[i].y - t[j].y;
                            if dy.abs() > 0.10 {
                                grad -= dy.signum()
                                    / (1. + (dy.signum() * (dy + e - f) * 4.).exp())
                                    / ids.len() as f64;
                            }
                        }
                    }
                    model.backward(&x[i], h, grad * t[i].gain, &mut g);
                    k += 1;
                }
            }
            step += 1;
            let lr =
                0.003 * (1. - 0.9 * epoch as f64 / E as f64) * (1. - 0.999_f64.powi(step)).sqrt()
                    / (1. - 0.9_f64.powi(step));
            for j in 0..n {
                let u = (g[j] / k as f64).clamp(-1., 1.);
                m[j] = 0.9 * m[j] + 0.1 * u;
                s[j] = 0.999 * s[j] + 0.001 * u * u;
                model.w[j] -= lr * (m[j] / (s[j].sqrt() + 1e-8) + 1e-4 * model.w[j]);
            }
        }
        let dev = if stage == "dev" {
            Some(
                v.iter()
                    .map(|a| (model.prediction(a) - a.y).abs())
                    .sum::<f64>()
                    / v.len() as f64,
            )
        } else {
            None
        };
        curve.serialize((epoch + 1, mae / t.len() as f64, dev))?;
    }
    let train = start.elapsed().as_secs_f64();
    let now = Instant::now();
    let pred = v.iter().map(|a| model.prediction(a)).collect::<Vec<_>>();
    let eval = now.elapsed().as_secs_f64();
    let file = format!("{TRACE}/{prefix}.json");
    let bytes = serde_json::to_vec(&model)?;
    fs::write(&file, &bytes)?;
    let now = Instant::now();
    let other: Network = serde_json::from_slice(&fs::read(file)?)?;
    let load = now.elapsed().as_secs_f64();
    ensure!(
        other.schema == "ef1/32" && other.arm == arm && other.w.len() == n && other.w == model.w
    );
    for (a, &p) in v.iter().zip(&pred) {
        ensure!(p.is_finite() && other.prediction(a) == p);
    }
    println!("{prefix} train={} groups={} inputs={} weights={n} batch={} fit_s={train:.6} infer_s={eval:.6} reload_s={load:.6} bytes={} sha256={:x}",t.len(),groups.len(),x[0].len()-1,v.len(),bytes.len(),Sha256::digest(&bytes));
    Ok(pred)
}
pub fn ensemble(a: &[Ex], arm: &str, dev: bool) -> Result<(Vec<Ex>, Vec<f64>, Vec<f64>)> {
    let t = a
        .iter()
        .filter(|x| x.fold >= if dev { 3 } else { 2 })
        .cloned()
        .collect::<Vec<_>>();
    let v = a
        .iter()
        .filter(|x| if dev { x.fold == 2 } else { x.fold < 2 })
        .cloned()
        .collect::<Vec<_>>();
    ensure!(!t.is_empty() && !v.is_empty());
    let stage = if dev { "dev" } else { "final" };
    let p = [192, 7391, 981]
        .par_iter()
        .map(|&seed| fit(&t, &v, arm, seed, stage))
        .collect::<Result<Vec<_>>>()?;
    let mut mean = vec![];
    let mut sd = vec![];
    for i in 0..v.len() {
        let m = p.iter().map(|r| r[i]).sum::<f64>() / 3.;
        mean.push(m);
        sd.push((p.iter().map(|r| (r[i] - m).powi(2)).sum::<f64>() / 2.).sqrt());
    }
    Ok((v, mean, sd))
}
fn vector(d: &Data, r: &Row, arm: &str, sigma: &Map<String, Vec<f64>>) -> Option<Ex> {
    let (a, b) = (d.feat(r.s), d.feat(r.b));
    let (p, q) = (a.descriptors, b.descriptors);
    let mut x = p.to_vec();
    x.extend(q);
    x.push(1000. / r.t);
    if arm != "plain" {
        for i in [2, 3, 4, 5] {
            for j in [2, 3, 4, 5] {
                x.push(p[i] * q[j]);
            }
        }
        x.extend([
            a.tanimoto(b),
            (p[5] - q[5]).abs(),
            p[4] / p[0],
            q[4] / q[0],
            p[4] * 300. / r.t,
        ]);
        for id in [r.s, r.b] {
            let raw = &d.mol[id].raw;
            for token in ["c", "n", "Cl", "F", "S", "C(=O)", "=O", "@", "1", "."] {
                x.push(raw.matches(token).count() as f64);
            }
        }
    }
    let mut base = -2.5;
    if arm.starts_with("dsc") {
        let ideal = r.ideal?;
        if arm == "dsc_residual" {
            base = ideal;
        }
        if arm == "dsc_joint" {
            x.extend([ideal, r.thermal[0], r.thermal[1]]);
        }
    }
    if arm.starts_with("surface") {
        let u = sigma.get(&d.mol[r.s].key)?;
        let w = sigma.get(&d.mol[r.b].key)?;
        if arm == "surface_plus" {
            x.extend(u);
            x.extend(w);
            x.extend([u[8] * w[9], u[9] * w[8], (u[7] - w[7]).abs()]);
        }
    }
    Some(Ex {
        id: r.n,
        g: r.group,
        panel: (r.panel, r.t.to_bits()),
        fold: r.fold,
        x,
        y: r.y,
        base,
        gain: 1.,
    })
}
pub fn run(d: &Data, dev: bool) -> Result<()> {
    let sigma = serde_json::from_slice(&fs::read(format!("{TRACE}/sigma.json"))?)?;
    let stage = if dev { "dev" } else { "final" };
    let mut log = csv::Writer::from_path(format!("{TRACE}/{stage}.csv"))?;
    log.write_record("arm,id,group,fold,y,raw,sd".split(','))?;
    let choice = format!("{OUT}/winner.txt");
    let win = if dev {
        String::new()
    } else {
        fs::read_to_string(&choice)?
    };
    let mut best = (f64::INFINITY, "");
    let mut report = csv::Writer::from_path(format!("{OUT}/{stage}.csv"))?;
    report.write_record("arm,rows,components,mae,rmse,raw_invalid".split(','))?;
    for arm in [
        "plain",
        "mse",
        "huber",
        "l1",
        "balanced",
        "contrast",
        "rank",
        "dsc_control",
        "dsc_residual",
        "dsc_joint",
        "surface_control",
        "surface_plus",
    ] {
        let broad = !arm.contains('_');
        if !dev && broad && !matches!(arm, "contrast" | "rank") && arm != win.trim() {
            continue;
        }
        let a = d
            .pure
            .iter()
            .filter(|r| !dev || r.fold >= 2)
            .filter_map(|r| vector(d, r, arm, &sigma))
            .collect::<Vec<_>>();
        let (v, p, sd) = ensemble(&a, arm, dev)?;
        let mut abs = 0.;
        let mut sq = 0.;
        let mut n = 0;
        let mut bad = 0;
        let mut groups = Set::new();
        for ((a, z), s) in v.iter().zip(p).zip(sd) {
            log.serialize((arm, a.id, a.g, a.fold, a.y, z, s))?;
            if a.fold != 1 {
                let e = z.min(-1e-10) - a.y;
                abs += e.abs();
                sq += e * e;
                n += 1;
                groups.insert(a.g);
                bad += usize::from(z >= 0.);
            }
        }
        let mae = abs / n as f64;
        println!("{stage} {arm} {n} MAE={mae}");
        report.serialize((arm, n, groups.len(), mae, (sq / n as f64).sqrt(), bad))?;
        report.flush()?;
        if broad && mae < best.0 {
            best = (mae, arm);
        }
    }
    if dev {
        fs::write(choice, format!("{}\n", best.1))?
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gradient() {
        let a = Ex {
            id: 1,
            g: 1,
            panel: (1, 0),
            fold: 3,
            x: vec![1.],
            y: 1.,
            base: 0.,
            gain: 1.,
        };
        let mut n = Network::init(&[a], "contrast", 123);
        let x = [0.3, 1.];
        let (h, _) = n.forward(&x);
        let mut g = vec![0.; n.w.len()];
        n.backward(&x, h, 1., &mut g);
        for (i, v) in g.iter().enumerate() {
            let old = n.w[i];
            n.w[i] = old + 1e-6;
            let p = n.forward(&x).1;
            n.w[i] = old - 1e-6;
            let q = n.forward(&x).1;
            n.w[i] = old;
            assert!(((p - q) / 2e-6 - v).abs() < 1e-8);
        }
    }
}
