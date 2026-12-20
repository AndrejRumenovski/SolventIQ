//! M1 binary mixture research. Fractions are solvent-only, before solute addition.
//! No conversion of mass to mole coordinates, no identification by common name.
use anyhow::{ensure, Result};
use nalgebra::SVector;

pub type Features = SVector<f64, 8>;
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Basis {
    Mass,
    Mole,
}
impl Basis {
    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "mass" => Ok(Self::Mass),
            "mole" => Ok(Self::Mole),
            _ => anyhow::bail!("unknown basis {s}"),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Mass => "mass",
            Self::Mole => "mole",
        }
    }
}
/// A component's structure identifier, solvent-only fraction, and pure x at the given T.
#[derive(Clone, Copy, Debug)]
pub struct Component<'a> {
    pub id: &'a str,
    pub fraction: f64,
    pub x: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Query<'a> {
    basis: Basis,
    t: f64,
    first: Component<'a>,
    second: Component<'a>,
}
pub fn normalize(x: f64, y: f64) -> Result<(f64, f64)> {
    ensure!(
        (0.0..=1.).contains(&x) && (0.0..=1.).contains(&y) && (x + y - 1.).abs() <= 1e-8,
        "invalid initial fractions"
    );
    ensure!(
        (x == 0.) == (y == 1.) && (x == 1.) == (y == 0.),
        "inconsistent endpoint"
    );
    Ok((x / (x + y), y / (x + y)))
}
impl<'a> Query<'a> {
    pub fn new(
        basis: Basis,
        t: f64,
        mut first: Component<'a>,
        mut second: Component<'a>,
    ) -> Result<Self> {
        ensure!(t > 0. && t.is_finite(), "invalid kelvin");
        ensure!(first.id != second.id, "identical solvents");
        for c in [first, second] {
            ensure!(
                !matches!(c.id.trim(), "" | "-") && c.x > 0. && c.x < 1.,
                "invalid solvent or pure endpoint"
            );
        }
        if first.id > second.id {
            std::mem::swap(&mut first, &mut second);
        }
        (first.fraction, second.fraction) = normalize(first.fraction, second.fraction)?;
        Ok(Self {
            basis,
            t,
            first,
            second,
        })
    }
    pub fn log_blend(&self) -> f64 {
        self.first.fraction * self.first.x.log10() + self.second.fraction * self.second.x.log10()
    }
    pub fn linear_x(&self) -> f64 {
        (self.first.fraction * self.first.x + self.second.fraction * self.second.x).log10()
    }
    pub fn features(&self, temperature: bool) -> Features {
        let (a, b) = (self.first.fraction, self.second.fraction);
        let d = a - b;
        let l = self.first.x.log10() - self.second.x.log10();
        let wa = f64::from(self.first.id == "O");
        let wb = f64::from(self.second.id == "O");
        let w = wa + wb;
        let scale = 4. * a * b * if temperature { 298.15 / self.t } else { 1. };
        Features::from_row_slice(&[
            1.,
            d * d,
            l.abs(),
            l * l,
            d * l,
            w,
            d * (wa - wb),
            l.abs() * w,
        ]) * scale
    }
}
#[derive(Clone, Debug)]
pub struct Model {
    pub basis: Basis,
    pub temperature: bool,
    pub beta: Features,
}
impl Model {
    /// Evaluate untruncated log10 x for error diagnostics, including nonphysical values.
    pub fn raw_log(&self, q: &Query) -> Result<f64> {
        ensure!(q.basis == self.basis, "basis mismatch");
        let y = q.log_blend() + q.features(self.temperature).dot(&self.beta);
        ensure!(y.is_finite(), "nonfinite model output");
        Ok(y)
    }
    /// Screen out infeasible values before downstream material balances.
    pub fn predict_x(&self, q: &Query) -> Result<f64> {
        let x = 10f64.powf(self.raw_log(q)?);
        ensure!(x > 0. && x < 1., "outside physically admissible range");
        Ok(x)
    }
}
