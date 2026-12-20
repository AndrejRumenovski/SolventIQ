//! Fixed-design P2-C regressors. Inputs are source SMILES and absolute kelvin.
//! Raw log10 predictions may be nonphysical and are returned for error audits.
use anyhow::{ensure, Context, Result};
use nalgebra::{DMatrix, DVector};
use serde::{Deserialize, Serialize};
use smartcore::{
    ensemble::random_forest_regressor::{RandomForestRegressor, RandomForestRegressorParameters},
    linalg::basic::matrix::DenseMatrix,
    xgboost::{XGRegressor, XGRegressorParameters},
};
use solventiq_chemistry::Features;
use std::collections::BTreeMap as Map;
const SEED: u64 = 20261220;
pub const D: usize = 25;
pub type Input = [f64; D];
pub fn inputs(a: &Features, b: &Features, t: f64) -> Result<Input> {
    ensure!(t.is_finite() && t > 0.);
    let mut x = [0.; D];
    for i in 0..8 {
        x[i] = a.descriptors[i];
        x[i + 8] = b.descriptors[i];
        x[i + 17] = (x[i] - x[i + 8]).abs();
    }
    x[16] = 1000. / t;
    ensure!(x.iter().all(|v| v.is_finite()));
    Ok(x)
}
pub fn median(mut x: Vec<f64>) -> Result<f64> {
    ensure!(!x.is_empty() && x.iter().all(|v| v.is_finite()));
    x.sort_by(f64::total_cmp);
    Ok((x[x.len() / 2] + x[(x.len() - 1) / 2]) * 0.5)
}
#[derive(Serialize, Deserialize)]
pub struct Scale {
    center: Input,
    sd: Input,
}
impl Scale {
    pub fn fit(rows: &[Input]) -> Result<Self> {
        ensure!(!rows.is_empty() && rows.iter().flatten().all(|v| v.is_finite()));
        let n = rows.len() as f64;
        let center = std::array::from_fn(|j| rows.iter().map(|r| r[j]).sum::<f64>() / n);
        let sd = std::array::from_fn(|j| {
            let s = (rows.iter().map(|r| (r[j] - center[j]).powi(2)).sum::<f64>() / n).sqrt();
            if s < 1e-12 {
                1.
            } else {
                s
            }
        });
        Ok(Self { center, sd })
    }
    fn apply(&self, r: &Input) -> Input {
        std::array::from_fn(|i| (r[i] - self.center[i]) / self.sd[i])
    }
}
fn hidden() -> Vec<(Input, f64)> {
    let mut state = SEED;
    let mut uniform = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 11) as f64 / (1u64 << 52) as f64 - 1.
    };
    (0..96)
        .map(|_| {
            (
                std::array::from_fn(|_| uniform() * (3. / D as f64).sqrt()),
                uniform(),
            )
        })
        .collect()
}
fn transform(x: &[Input], neural: bool) -> DMatrix<f64> {
    let weights = hidden();
    DMatrix::from_fn(x.len(), if neural { 96 } else { D }, |i, j| {
        if neural {
            let (coef, bias) = &weights[j];
            (coef.iter().zip(x[i]).map(|(w, v)| w * v).sum::<f64>() + bias).tanh()
        } else {
            x[i][j]
        }
    })
}
#[derive(Serialize, Deserialize)]
struct Linear {
    coef: Vec<f64>,
    bias: f64,
    neural: bool,
}
impl Linear {
    fn fit(x: &[Input], y: &[f64], lambda: f64, neural: bool) -> Result<Self> {
        let mut matrix = transform(x, neural);
        let mut center = Vec::new();
        for mut col in matrix.column_iter_mut() {
            let m = col.mean();
            center.push(m);
            col.add_scalar_mut(-m);
        }
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        let target = DVector::from_iterator(y.len(), y.iter().map(|v| v - mean));
        let mut g = matrix.tr_mul(&matrix);
        for j in 0..g.ncols() {
            g[(j, j)] += lambda;
        }
        let w = g
            .svd(true, true)
            .solve(&matrix.tr_mul(&target), 1e-7)
            .map_err(anyhow::Error::msg)?;
        let bias = mean - w.dot(&DVector::from_vec(center));
        Ok(Self {
            coef: w.as_slice().to_vec(),
            bias,
            neural,
        })
    }
    fn predict(&self, x: &[Input]) -> Vec<f64> {
        let vals = transform(x, self.neural) * DVector::from_column_slice(&self.coef);
        vals.iter().map(|v| self.bias + v).collect()
    }
}
type Forest = RandomForestRegressor<f64, f64, DenseMatrix<f64>, Vec<f64>>;
type Boost = XGRegressor<f64, f64, DenseMatrix<f64>, Vec<f64>>;
#[derive(Serialize, Deserialize)]
enum Regressor {
    Linear(Linear),
    Forest(Forest),
    Boost(Boost),
}
#[derive(Serialize, Deserialize)]
pub struct DescriptorModel {
    scale: Scale,
    model: Regressor,
}
fn dense(x: &[Input]) -> Result<DenseMatrix<f64>> {
    Ok(DenseMatrix::new(
        x.len(),
        D,
        x.as_flattened().to_vec(),
        false,
    )?)
}
impl DescriptorModel {
    pub fn fit(name: &str, x: &[Input], y: &Vec<f64>) -> Result<Self> {
        ensure!(x.len() == y.len() && y.iter().all(|v| v.is_finite()));
        let scale = Scale::fit(x)?;
        let z: Vec<_> = x.iter().map(|r| scale.apply(r)).collect();
        let model = match name {
            "ols" | "ridge" | "tanh" => Regressor::Linear(Linear::fit(
                &z,
                y,
                if name == "ols" { 0. } else { 100. },
                name == "tanh",
            )?),
            "rf" => Regressor::Forest(Forest::fit(
                &dense(&z)?,
                y,
                RandomForestRegressorParameters::default()
                    .with_n_trees(24)
                    .with_max_depth(12)
                    .with_min_samples_leaf(10)
                    .with_m(8usize)
                    .with_seed(SEED),
            )?),
            "boost" => Regressor::Boost(Boost::fit(
                &dense(&z)?,
                y,
                XGRegressorParameters::default()
                    .with_n_estimators(40)
                    .with_learning_rate(0.1)
                    .with_max_depth(4)
                    .with_min_child_weight(10)
                    .with_seed(SEED)
                    .with_base_score(y.iter().sum::<f64>() / y.len() as f64),
            )?),
            _ => anyhow::bail!("unknown model"),
        };
        Ok(Self { scale, model })
    }
    pub fn predict(&self, x: &[Input]) -> Result<Vec<f64>> {
        ensure!(!x.is_empty() && x.iter().flatten().all(|v| v.is_finite()));
        let z: Vec<_> = x.iter().map(|r| self.scale.apply(r)).collect();
        let y = match &self.model {
            Regressor::Linear(m) => m.predict(&z),
            Regressor::Forest(m) => m.predict(&dense(&z)?)?,
            Regressor::Boost(m) => m.predict(&dense(&z)?)?,
        };
        ensure!(y.iter().all(|v| v.is_finite()));
        Ok(y)
    }
}
/// Fixed Tanimoto-kernel posterior mean for residuals only.
#[derive(Serialize, Deserialize)]
pub struct Residuals {
    features: Vec<Features>,
    alpha: Vec<f64>,
    center: f64,
}
impl Residuals {
    pub fn fit(residuals: Map<usize, Vec<f64>>, dict: &[Features]) -> Result<Self> {
        let n = residuals.len();
        ensure!(n > 0 && residuals.keys().all(|k| *k < dict.len()));
        let features: Vec<_> = residuals.keys().map(|s| dict[*s].clone()).collect();
        let mut targets =
            DVector::from_vec(residuals.into_values().map(median).collect::<Result<_>>()?);
        let center = targets.mean();
        targets.add_scalar_mut(-center);
        let k = DMatrix::from_fn(n, n, |i, j| {
            features[i].tanimoto(&features[j]) + if i == j { 0.1 } else { 0. }
        });
        let alpha = k.cholesky().context("singular kernel")?.solve(&targets);
        Ok(Self {
            features,
            alpha: alpha.as_slice().to_vec(),
            center,
        })
    }
    pub fn predict(&self, solute: &Features) -> (f64, f64) {
        let mut mx = 0_f64;
        let mut predicted = self.center;
        for (x, w) in self.features.iter().zip(&self.alpha) {
            let s = solute.tanimoto(x);
            mx = mx.max(s);
            predicted += s * w;
        }
        (predicted, mx)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linear_and_finite() {
        let x: Vec<_> = (0..50).map(|i| [i as f64; D]).collect();
        let y: Vec<_> = x.iter().map(|r| 2. * r[0] - 10.).collect();
        let m = DescriptorModel::fit("ols", &x, &y).unwrap();
        let p = m.predict(&x).unwrap();
        for (a, b) in y.iter().zip(p) {
            assert!((a - b).abs() < 1e-10);
        }
        assert!(m.predict(&[[f64::INFINITY; D]]).is_err());
        assert!(median(vec![]).is_err());
        assert_eq!(median(vec![1., 3.]).unwrap(), 2.);
    }
    #[test]
    fn independent_kernel() {
        let mut f = Features {
            descriptors: [0.; 8],
            fingerprint: [0; 32],
        };
        f.fingerprint[0] = 1;
        let mut h = f.clone();
        h.fingerprint[0] = 2;
        let r = Residuals::fit(Map::from([(0, vec![0.]), (1, vec![2.])]), &[f.clone(), h]).unwrap();
        assert!((r.predict(&f).0 - (1. - 1. / 1.1)).abs() < 1e-12);
        assert!(inputs(&f, &f, 0.).is_err());
    }
}
