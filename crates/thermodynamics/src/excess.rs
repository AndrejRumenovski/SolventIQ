//! Caller-supplied liquid models, pure-liquid reference state.
//! No fitted parameter tables, group assignment or stability guarantee here.
use super::*;

fn require(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Failure::InvalidUnitsOrValue)
    }
}
fn fractions(x: &[f64]) -> Result<()> {
    require(
        x.len() >= 2
            && x.iter().all(|v| (0.0..=1.).contains(v))
            && (x.iter().sum::<f64>() - 1.).abs() < 1e-12,
    )
}
fn positive(v: f64) -> bool {
    v.is_finite() && v > 0.
}
fn weighted(x: &[f64], v: &[f64]) -> f64 {
    x.iter().zip(v).map(|(a, b)| a * b).sum()
}
fn combinatorial(x: &[f64], r: &[f64], q: &[f64]) -> Result<Vec<f64>> {
    fractions(x)?;
    require(x.len() == r.len() && r.len() == q.len() && r.iter().chain(q).all(|v| positive(*v)))?;
    let rv = weighted(x, r);
    let qa = weighted(x, q);
    require(positive(rv) && positive(qa))?;
    (0..x.len())
        .map(|i| {
            let v = r[i] / rv;
            let f = q[i] / qa;
            finite(v.ln() + 1. - v - 5. * q[i] * (1. - v / f + (v / f).ln()))
        })
        .collect()
}
// Surface interaction contribution per component or subgroup. The matrix
// stores signed Kelvin in exp(b_ij/T) with explicit zero self energies.
fn residual(t: Kelvin, x: &[f64], q: &[f64], b: &[Vec<f64>]) -> Result<Vec<f64>> {
    let n = q.len();
    require(n == b.len() && x.len() == n)?;
    let total = weighted(x, q);
    require(positive(total))?;
    let theta = (0..n).map(|i| x[i] * q[i] / total).collect::<Vec<_>>();
    let mut sums = vec![0.; n];
    let mut tau = Vec::with_capacity(n);
    for (i, row) in b.iter().enumerate() {
        require(row.len() == n && row[i] == 0.)?;
        let mut a = vec![];
        for (j, v) in row.iter().enumerate() {
            let p = (v / t.0).exp();
            require(v.is_finite() && positive(p))?;
            sums[j] += theta[i] * p;
            a.push(p);
        }
        tau.push(a);
    }
    require(sums.iter().all(|v| positive(*v)))?;
    (0..n)
        .map(|i| {
            finite(
                q[i] * (1.
                    - sums[i].ln()
                    - (0..n).map(|j| theta[j] * tau[i][j] / sums[j]).sum::<f64>()),
            )
        })
        .collect()
}
/// UNIQUAC z=10. Requires positive r, q and b_ij in kelvin, tau=exp(b/T).
pub fn uniquac_ln_gamma(
    t: Kelvin,
    x: &[f64],
    r: &[f64],
    q: &[f64],
    b: &[Vec<f64>],
) -> Result<Vec<f64>> {
    let c = combinatorial(x, r, q)?;
    let a = residual(t, x, q, b)?;
    c.iter().zip(a).map(|(u, v)| finite(u + v)).collect()
}
/// Original UNIFAC. Subgroup counts per component and full *subgroup*
/// matrix a_ij in kelvin, psi=exp(-a/T). No defaults for missing pairs.
pub fn unifac_ln_gamma(
    t: Kelvin,
    x: &[f64],
    counts: &[Vec<u32>],
    r: &[f64],
    q: &[f64],
    a: &[Vec<f64>],
) -> Result<Vec<f64>> {
    fractions(x)?;
    require(
        counts.len() == x.len()
            && !r.is_empty()
            && r.len() == q.len()
            && r.iter().chain(q).all(|v| positive(*v)),
    )?;
    let mut nr = vec![];
    let mut nq = vec![];
    let mut all = vec![0.; q.len()];
    let b = a
        .iter()
        .map(|row| row.iter().map(|v| -v).collect())
        .collect::<Vec<Vec<f64>>>();
    let mut pure = vec![];
    for (i, c) in counts.iter().enumerate() {
        require(c.len() == q.len() && c.iter().any(|v| *v > 0))?;
        let z = c.iter().map(|&v| f64::from(v)).collect::<Vec<_>>();
        for (j, u) in z.iter().enumerate() {
            all[j] += x[i] * u;
        }
        nr.push(weighted(&z, r));
        nq.push(weighted(&z, q));
        pure.push(residual(t, &z, q, &b)?);
    }
    let mix = residual(t, &all, q, &b)?;
    let c = combinatorial(x, &nr, &nq)?;
    (0..x.len())
        .map(|i| {
            finite(
                c[i] + (0..q.len())
                    .map(|j| f64::from(counts[i][j]) * (mix[j] - pure[i][j]))
                    .sum::<f64>(),
            )
        })
        .collect()
}

impl IsothermalNrtl {
    /// Minimum sampled dimensionless tangent-plane distance. A value well
    /// below zero falsifies homogeneous stability. A grid cannot prove it.
    pub fn tangent_screen(&self, x: MoleFraction, steps: usize) -> Result<f64> {
        require(x.0 < 1. && (2..=1_000_000).contains(&steps))?;
        let mirror = Self {
            t: self.t,
            tau: [self.tau[1], self.tau[0]],
            g: [self.g[1], self.g[0]],
        };
        let mu = |u: f64| -> Result<[f64; 2]> {
            let a = MoleFraction::new(u)?;
            let b = MoleFraction::new(1. - u)?;
            Ok([
                finite(u.ln() + self.ln_gamma(self.t, a)?)?,
                finite((-u).ln_1p() + mirror.ln_gamma(self.t, b)?)?,
            ])
        };
        let at = mu(x.0)?;
        let mut min = (-at[0]).min(-at[1]).min(0.);
        for i in 1..steps {
            let z = i as f64 / steps as f64;
            let p = mu(z)?;
            min = min.min(finite(z * (p[0] - at[0]) + (1. - z) * (p[1] - at[1]))?);
        }
        Ok(min)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thermo_ternary() {
        let t = Kelvin::new(318.15).unwrap();
        let b = [
            vec![0., -60.28, -23.71],
            vec![-89.57, 0., 135.9],
            vec![-545.8, -245.4, 0.],
        ];
        let r = [1.87, 3.19, 5.17];
        let q = [1.72, 2.4, 4.4];
        let v = uniquac_ln_gamma(t, &[0.1311, 0.033, 0.8359], &r, &q, &b).unwrap();
        for (a, u) in v.iter().zip([7.1533533992, 1.25052436922, 1.060392792605]) {
            assert!((a.exp() - u).abs() < 1e-9);
        }
        for i in 0..3 {
            let mut x = [0.; 3];
            x[i] = 1.;
            assert!(uniquac_ln_gamma(t, &x, &r, &q, &b).unwrap()[i].abs() < 1e-12);
        }
        assert!(uniquac_ln_gamma(t, &[0.1, 0.1, 0.1], &r, &q, &b).is_err());
        assert!(uniquac_ln_gamma(t, &[0., 0., 1.], &r, &q, &b[..2]).is_err());
    }
    #[test]
    fn hexane_butanone_reference() {
        let b = [
            vec![0., 0., 476.4],
            vec![0., 0., 476.4],
            vec![26.76, 26.76, 0.],
        ];
        let c = [vec![2, 4, 0], vec![1, 1, 1]];
        let f = |x, t| {
            unifac_ln_gamma(
                Kelvin::new(t).unwrap(),
                &[x, 1. - x],
                &c,
                &[0.9011, 0.6744, 1.6724],
                &[0.848, 0.54, 1.488],
                &b,
            )
        };
        for (x, y) in [
            (0.01, [3.4821831255685733, 1.0001195247041665]),
            (0.5, [1.4276025835624184, 1.3646545010104223]),
            (0.99, [1.0001821999375151, 4.174112763171011]),
        ] {
            for (v, a) in f(x, 333.15).unwrap().iter().zip(y) {
                assert!((v.exp() - a).abs() < 1e-10);
            }
        }
        assert!(f(1., 333.15).unwrap()[0].abs() < 1e-12);
        assert!(f(0.4, 0.001).is_err());
    }
    #[test]
    fn metastable_grid() {
        let t = Kelvin::new(300.).unwrap();
        let x = MoleFraction::new(0.1).unwrap();
        let a = Nrtl {
            b12_k: 450.,
            b21_k: 450.,
            alpha: 0.,
        }
        .prepare(t)
        .unwrap();
        assert!(a.curvature(x).unwrap() > 0.);
        assert!(a.tangent_screen(x, 2000).unwrap() < -0.01);
        assert!(a.tangent_screen(x, 1).is_err());
        let ideal = Nrtl {
            b12_k: 0.,
            b21_k: 0.,
            alpha: 0.3,
        }
        .prepare(t)
        .unwrap();
        assert!(ideal.tangent_screen(x, 1000).unwrap() > -1e-12);
    }
}
