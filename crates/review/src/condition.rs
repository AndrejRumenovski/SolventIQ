//! Experimental conditional residual model. All members must be for one
//! independently verified solute, form, protocol and temperature. No assay
//! values are present in the initial request or acquisition score.
use anyhow::{ensure, Result};
use solventiq_chemistry::Features;
pub const VERSION: &str = "SIQ2-covariance/1";
const NOISE: f64 = 0.0324;
#[derive(Clone, Copy)]
pub struct Member<'a> {
    pub solvent_id: &'a str,
    pub solvent: &'a Features,
    pub baseline_log10: f64,
}
pub struct Panel {
    base: Vec<f64>,
    prior: Vec<Vec<f64>>,
    cov: Vec<Vec<f64>>,
    residual: Vec<f64>,
    observed: Vec<(usize, f64)>,
    queries: usize,
}
pub struct Estimate {
    pub gp: f64,
    pub offset: f64,
    pub affine: f64,
    pub nearest: f64,
    pub weighted: f64,
    pub sd: f64,
    /// Local estimate for controlled comparisons only.
    pub local: f64,
}
fn kernel(x: &Features, y: &Features) -> f64 {
    let scales = [100., 7., 1., 2., 40., 2., 3., 1.];
    let d: f64 = scales
        .iter()
        .enumerate()
        .map(|(i, s)| ((x.descriptors[i] - y.descriptors[i]) / s).powi(2))
        .sum();
    0.42 + 0.19 * (-0.22 * d).exp() + 0.09 * x.tanimoto(y)
}
impl Panel {
    pub fn new(rows: &[Member<'_>], queries: usize) -> Result<Self> {
        ensure!(queries > 0 && queries <= rows.len());
        let mut ids = std::collections::BTreeSet::new();
        for r in rows {
            ensure!(
                !r.solvent_id.trim().is_empty()
                    && ids.insert(r.solvent_id)
                    && r.solvent_id.trim() == r.solvent_id,
                "missing or repeated solvent"
            );
            ensure!(
                r.baseline_log10.is_finite()
                    && r.baseline_log10 < 0.
                    && 10f64.powf(r.baseline_log10) > 0.
            );
            ensure!(
                r.solvent.descriptors.iter().all(|x| x.is_finite())
                    && r.solvent.descriptors[0] > 0.
            );
        }
        let cov: Vec<Vec<_>> = rows
            .iter()
            .map(|a| rows.iter().map(|b| kernel(a.solvent, b.solvent)).collect())
            .collect();
        Ok(Self {
            base: rows.iter().map(|x| x.baseline_log10).collect(),
            prior: cov.clone(),
            cov,
            residual: vec![0.; rows.len()],
            observed: vec![],
            queries,
        })
    }
    fn available(&self, i: usize) -> bool {
        i >= self.queries && i < self.base.len() && !self.observed.iter().any(|x| x.0 == i)
    }
    pub fn next_reference(&self) -> Option<usize> {
        let score = |j: usize| -> f64 {
            (0..self.queries)
                .map(|i| self.cov[i][j].powi(2) / (self.cov[j][j] + NOISE))
                .sum()
        };
        (self.queries..self.base.len())
            .filter(|&i| self.available(i))
            .max_by(|&a, &b| score(a).total_cmp(&score(b)).then(b.cmp(&a)))
    }
    pub fn observe(&mut self, i: usize, log10_x: f64) -> Result<()> {
        ensure!(self.available(i), "reference unavailable");
        ensure!(
            log10_x.is_finite() && log10_x < 0. && 10f64.powf(log10_x) > 0.,
            "invalid measured log10 mole fraction"
        );
        let delta = log10_x - self.base[i];
        let err = delta - self.residual[i];
        let col = self.cov.iter().map(|r| r[i]).collect::<Vec<_>>();
        let d = col[i] + NOISE;
        ensure!(d.is_finite() && d > 0.);
        for (j, row) in self.cov.iter_mut().enumerate() {
            let w = col[j] / d;
            self.residual[j] += w * err;
            for (v, x) in row.iter_mut().zip(&col) {
                *v -= w * x
            }
        }
        self.observed.push((i, delta));
        Ok(())
    }
    /// Raw research estimates can exceed the physical range. Never treat these
    /// as observations or propagate an unverified scale to a process decision.
    pub fn estimate(&self, i: usize) -> Result<Estimate> {
        ensure!(i < self.queries);
        let m = self.observed.len().max(1) as f64;
        let shift = self.observed.iter().map(|p| p.1).sum::<f64>() / m;
        let center = self.observed.iter().map(|p| self.base[p.0]).sum::<f64>() / m;
        let (mut local_sum, mut local_weight) = (0., 0.);
        let (mut num, mut den, mut weights, mut sum) = (0., 0.3, 0., 0.);
        for &(j, r) in &self.observed {
            let a = self.base[j] - center;
            num += a * (r - shift);
            den += a * a;
            let w = self.prior[i][j] - 0.42;
            let sharp = w.powi(8);
            local_sum += sharp * r;
            local_weight += sharp;
            weights += w;
            sum += w * r;
        }
        let nearest = self
            .observed
            .iter()
            .max_by(|a, b| self.prior[i][a.0].total_cmp(&self.prior[i][b.0]))
            .map_or(0., |p| p.1);
        let b = self.base[i];
        Ok(Estimate {
            gp: b + self.residual[i],
            local: b + if local_weight > 0. {
                local_sum / local_weight
            } else {
                shift
            },
            offset: b + shift,
            affine: b + shift + (b - center) * num / den,
            nearest: b + nearest,
            weighted: b + if weights > 0. { sum / weights } else { shift },
            sd: (self.cov[i][i] + NOISE).sqrt(),
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guard_and_update() {
        let a = solventiq_chemistry::features("CCO").unwrap();
        let m = |id| Member {
            solvent_id: id,
            solvent: &a,
            baseline_log10: -2.,
        };
        assert!(Panel::new(&[m("A"), m("A")], 1).is_err());
        let mut p = Panel::new(&[m("A"), m("B")], 1).unwrap();
        assert!(p.observe(0, -1.).is_err() && p.observe(1, f64::NAN).is_err());
        assert_eq!(p.next_reference(), Some(1));
        p.observe(1, -1.).unwrap();
        assert!((p.estimate(0).unwrap().gp + 2. - 0.7 / 0.7324).abs() < 1e-12);
        assert!(p.observe(1, -1.).is_err());
        assert!(p.next_reference().is_none());
        assert!((p.estimate(0).unwrap().local + 1.).abs() < 1e-12);
    }
}
