//! Fixed-specification character baselines and an ideal solubility control for P2-B.
use anyhow::{ensure, Context, Result};
use nalgebra::{DMatrix, DVector};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
pub type Sparse = Vec<(usize, f64)>;

/// Return log10 x for pure crystalline solute, no heat-capacity correction or nonideality.
pub fn ideal(t: f64, tm: f64, h_kj: f64) -> Option<f64> {
    if !(0. < t && t < tm && tm.is_finite() && h_kj > 0.) {
        return None;
    }
    let y = -1000. * h_kj * (1. / t - 1. / tm) / (8.31446261815324 * std::f64::consts::LN_10);
    (y.is_finite() && y < 0.).then_some(y)
}
pub fn median(v: &mut [f64]) -> f64 {
    assert!(!v.is_empty());
    v.sort_by(f64::total_cmp);
    (v[v.len() / 2] + v[(v.len() - 1) / 2]) * 0.5
}
fn grams(s: &str) -> impl Iterator<Item = &str> {
    assert!(s.is_ascii());
    (1..=3).flat_map(move |n| (0..(s.len() + 1).saturating_sub(n)).map(move |j| &s[j..j + n]))
}
pub fn vocabulary<'a>(ss: &Set<&'a str>, offset: usize) -> Map<&'a str, usize> {
    let mut n = Map::new();
    for s in ss {
        for g in grams(s).collect::<Set<_>>() {
            *n.entry(g).or_insert(0usize) += 1;
        }
    }
    n.into_iter()
        .filter(|(_, f)| *f >= 3)
        .enumerate()
        .map(|(i, (g, _))| (g, i + offset))
        .collect()
}
pub fn features(s: &str, v: &Map<&str, usize>) -> (Sparse, f64) {
    let mut hits = Map::new();
    let (mut total, mut dropped) = (0, 0);
    for g in grams(s) {
        total += 1;
        if let Some(&i) = v.get(g) {
            *hits.entry(i).or_insert(0.) += 1.;
        } else {
            dropped += 1;
        }
    }
    let norm = hits.values().map(|x| x * x).sum::<f64>().sqrt();
    (
        hits.into_iter().map(|(i, x)| (i, x / norm)).collect(),
        dropped as f64 / total.max(1) as f64,
    )
}
pub fn cosine(a: &Sparse, b: &Sparse) -> f64 {
    let (mut i, mut j, mut s) = (0, 0, 0.);
    while i < a.len() && j < b.len() {
        match a[i].0.cmp(&b[j].0) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                s += a[i].1 * b[j].1;
                i += 1;
                j += 1;
            }
        }
    }
    s
}
/// Sufficient statistics allow nested feature ablations without a dense row matrix.
/// Feature 0 is the unpenalized intercept. Training targets are not rescaled.
pub struct RidgeStats {
    gram: DMatrix<f64>,
    rhs: DVector<f64>,
}
impl RidgeStats {
    pub fn new(dim: usize) -> Self {
        Self {
            gram: DMatrix::zeros(dim, dim),
            rhs: DVector::zeros(dim),
        }
    }
    pub fn update(&mut self, row: &Sparse, y: f64) {
        for (k, &(j, b)) in row.iter().enumerate() {
            self.rhs[j] += b * y;
            for &(i, a) in &row[k..] {
                self.gram[(i, j)] += a * b;
            }
        }
    }
    pub fn solve(&self, d: usize) -> Result<Vec<f64>> {
        ensure!(d > 0 && d <= self.rhs.len() && self.gram[(0, 0)] > 0.);
        let mut g = self.gram.view((0, 0), (d, d)).into_owned();
        for i in 1..d {
            g[(i, i)] += 1.;
        }
        let rhs = self.rhs.rows(0, d);
        let w = g
            .clone()
            .cholesky()
            .context("ridge factorization failed")?
            .solve(&rhs);
        for i in 0..d {
            for j in 0..i {
                g[(j, i)] = g[(i, j)];
            }
        }
        let residual = (g * &w - rhs).norm() / rhs.norm().max(1.);
        ensure!(residual < 1e-10, "normal-equation residual {residual}");
        Ok(w.as_slice().to_owned())
    }
}
pub fn pred(w: &[f64], x: &Sparse) -> f64 {
    x.iter()
        .take_while(|(i, _)| *i < w.len())
        .map(|&(i, a)| w[i] * a)
        .sum()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn physical() {
        assert!(ideal(300., 300., 1.).is_none());
        assert!(ideal(1., 300., f64::NAN).is_none());
        assert!(
            (ideal(250., 500., 8.31446261815324 / 2.).unwrap() + 1. / std::f64::consts::LN_10)
                .abs()
                < 1e-13
        );
    }
    #[test]
    fn ridge() {
        let mut g = RidgeStats::new(2);
        assert!(g.solve(2).is_err());
        for x in [-1., 1.] {
            g.update(&vec![(0, 1.), (1, x)], 1. + 3. * x);
        }
        let w = g.solve(2).unwrap();
        assert!((w[0] - 1.).abs() < 1e-12);
        assert!((w[1] - 2.).abs() < 1e-12);
        assert!((g.solve(1).unwrap()[0] - 1.).abs() < 1e-12);
    }
    #[test]
    fn strings() {
        let ss = Set::from(["CCCC", "CCCN", "CCO"]);
        let v = vocabulary(&ss, 1);
        assert_eq!(v.len(), 2);
        let (a, o) = features("CCCN", &v);
        assert!(o > 0.);
        assert!((cosine(&a, &a) - 1.).abs() < 1e-12);
        assert!(features("N", &v).0.is_empty());
    }
}
