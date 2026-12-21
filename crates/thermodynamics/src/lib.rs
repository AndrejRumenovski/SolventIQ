//! One pure crystal in equilibrium with one homogeneous binary liquid.
//! A zero residual alone gives no guarantee of phase stability or uniqueness.
//! See research/thermodynamics/engine/verification_report.md.
pub mod excess;
use roots::{find_root_brent, SearchError, SimpleConvergency};

pub const R: f64 = 8.314_462_618_153_24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    InvalidUnitsOrValue,
    AboveMeltingPoint,
    OutsideFusionDomain,
    NonFinite,
    Unphysical,
    NoBracket,
    NoConvergence,
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Failure {}
type Result<T> = std::result::Result<T, Failure>;
fn finite(v: f64) -> Result<f64> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Failure::NonFinite)
    }
}
macro_rules! unit {
    ($symbol:ident,$valid:expr) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $symbol(f64);
        impl $symbol {
            pub fn new(value: f64) -> Result<Self> {
                if finite(value).is_ok() && ($valid)(value) {
                    Ok(Self(value))
                } else {
                    Err(Failure::InvalidUnitsOrValue)
                }
            }
            pub fn value(self) -> f64 {
                self.0
            }
        }
    };
}
unit!(Kelvin, |v| v > 0.);
unit!(JoulePerMol, |v| v > 0.);
unit!(DeltaCpJPerMolK, |_| true);
unit!(MoleFraction, |v| v > 0. && v <= 1.);
#[derive(Clone, Copy, Debug)]
pub struct Fusion {
    pub melting: Kelvin,
    pub heat: JoulePerMol,
    pub delta_cp: DeltaCpJPerMolK,
}
impl Fusion {
    /// Constant liquid-minus-solid heat capacity, ideal solid reference.
    pub fn ln_activity(&self, t: Kelvin) -> Result<f64> {
        let dt = self.melting.0 - t.0;
        if dt < 0. {
            return Err(Failure::AboveMeltingPoint);
        }
        if finite(self.heat.0 - self.delta_cp.0 * dt)? <= 0. {
            return Err(Failure::OutsideFusionDomain);
        }
        let u = finite(dt / t.0)?;
        let correction = if u < 1e-4 {
            u * u * (0.5 + u * (-1. / 3. + u * (0.25 - u / 5.)))
        } else {
            u - u.ln_1p()
        };
        let y = finite((-self.heat.0 / self.melting.0 * u + self.delta_cp.0 * correction) / R)?;
        if y > 0. {
            return Err(Failure::OutsideFusionDomain);
        }
        Ok(y)
    }
    pub fn ideal_x(&self, t: Kelvin) -> Result<MoleFraction> {
        MoleFraction::new(self.ln_activity(t)?.exp()).map_err(|_| Failure::Unphysical)
    }
    /// Dimensionless chemical potential mismatch divided by RT.
    pub fn residual(&self, t: Kelvin, x: MoleFraction, model: &impl Activity) -> Result<f64> {
        finite(x.0.ln() + model.ln_gamma(t, x)? - self.ln_activity(t)?)
    }
    /// Solve on a user-specified positive bracket in log composition.
    /// Report failure if the final dimensionless residual exceeds 1e-10.
    pub fn solve(
        &self,
        t: Kelvin,
        model: &impl Activity,
        bounds: [MoleFraction; 2],
        max_iter: usize,
    ) -> Result<MoleFraction> {
        let [lo, hi] = bounds;
        if lo.0 >= hi.0 || max_iter == 0 {
            return Err(Failure::InvalidUnitsOrValue);
        }
        let target = self.ln_activity(t)?;
        let f = |y: f64| -> Result<f64> {
            let x = MoleFraction::new(y.exp())?;
            finite(y + model.ln_gamma(t, x)? - target)
        };
        let a = lo.0.ln();
        let b = hi.0.ln();
        let (fa, fb) = (f(a)?, f(b)?);
        if fa.abs() < 1e-12 {
            return Ok(lo);
        }
        if fb.abs() < 1e-12 {
            return Ok(hi);
        }
        if fa.is_sign_positive() == fb.is_sign_positive() {
            return Err(Failure::NoBracket);
        }
        let mut failure = None;
        let result = find_root_brent(
            a,
            b,
            |y| match f(y) {
                Ok(z) => z,
                Err(e) => {
                    failure = Some(e);
                    f64::NAN
                }
            },
            &mut SimpleConvergency {
                eps: 1e-12,
                max_iter,
            },
        );
        if let Some(e) = failure {
            return Err(e);
        }
        let root = result.map_err(|e| {
            if e == SearchError::NoBracketing {
                Failure::NoBracket
            } else {
                Failure::NoConvergence
            }
        })?;
        let x = MoleFraction::new(root.exp())?;
        if root < a || root > b || self.residual(t, x, model)?.abs() > 1e-10 {
            return Err(Failure::NoConvergence);
        }
        Ok(x)
    }
}
/// Natural-log activity coefficient of component 1 in the pure-liquid convention.
pub trait Activity {
    fn ln_gamma(&self, t: Kelvin, x: MoleFraction) -> Result<f64>;
}
pub struct Ideal;
impl Activity for Ideal {
    fn ln_gamma(&self, _: Kelvin, _: MoleFraction) -> Result<f64> {
        Ok(0.)
    }
}
/// Fixed gamma is a local approximation only.
pub struct FixedGamma(f64);
impl FixedGamma {
    pub fn new(g: f64) -> Result<Self> {
        if finite(g)? > 0. {
            Ok(Self(g.ln()))
        } else {
            Err(Failure::InvalidUnitsOrValue)
        }
    }
}
impl Activity for FixedGamma {
    fn ln_gamma(&self, _: Kelvin, _: MoleFraction) -> Result<f64> {
        Ok(self.0)
    }
}
/// Binary NRTL with dimensionless tau_ij = b_ij (kelvin) / T (kelvin).
#[derive(Clone, Copy)]
pub struct Nrtl {
    pub b12_k: f64,
    pub b21_k: f64,
    pub alpha: f64,
}
impl Activity for Nrtl {
    fn ln_gamma(&self, t: Kelvin, x: MoleFraction) -> Result<f64> {
        if finite(self.alpha)? < 0. {
            return Err(Failure::InvalidUnitsOrValue);
        }
        let (t12, t21) = (finite(self.b12_k / t.0)?, finite(self.b21_k / t.0)?);
        let (g12, g21) = (
            finite((-self.alpha * t12).exp())?,
            finite((-self.alpha * t21).exp())?,
        );
        if g12 == 0. || g21 == 0. {
            return Err(Failure::OutsideFusionDomain);
        }
        let x1 = x.0;
        let x2 = 1. - x1;
        let d1 = x1 + x2 * g21;
        let d2 = x2 + x1 * g12;
        finite(t21 * (x2 * g21 / d1).powi(2) + t12 * g12 * (x2 / d2).powi(2))
    }
}

/// A fixed isotherm avoids recomputing two interaction exponentials per
/// residual. Reject a temperature change instead of silently reusing terms.
#[derive(Clone, Copy, Debug)]
pub struct IsothermalNrtl {
    t: Kelvin,
    tau: [f64; 2],
    g: [f64; 2],
}
impl Nrtl {
    pub fn prepare(&self, t: Kelvin) -> Result<IsothermalNrtl> {
        if finite(self.alpha)? < 0. {
            return Err(Failure::InvalidUnitsOrValue);
        }
        let tau = [finite(self.b12_k / t.0)?, finite(self.b21_k / t.0)?];
        let g = tau.map(|x| (-self.alpha * x).exp());
        for a in g {
            if finite(a)? == 0. {
                return Err(Failure::OutsideFusionDomain);
            }
        }
        Ok(IsothermalNrtl { t, tau, g })
    }
}
impl Activity for IsothermalNrtl {
    fn ln_gamma(&self, t: Kelvin, x: MoleFraction) -> Result<f64> {
        if self.t != t {
            return Err(Failure::InvalidUnitsOrValue);
        }
        let [a, b] = self.tau;
        let [u, v] = self.g;
        let y = 1. - x.0;
        finite(b * (y * v / (x.0 + y * v)).powi(2) + a * u * (y / (y + x.0 * u)).powi(2))
    }
}
impl IsothermalNrtl {
    /// Local curvature of G_mix/(RT) for the binary solution. Nonpositive
    /// values rule out strict local stability. Positive does not rule out
    /// demixing at finite separation or another solid.
    pub fn curvature(&self, x: MoleFraction) -> Result<f64> {
        let [a, b] = self.tau;
        let [u, v] = self.g;
        let y = 1. - x.0;
        if y <= 0. {
            return Err(Failure::InvalidUnitsOrValue);
        }
        finite(
            1. / (x.0 * y)
                - 2. * (b * v * v / (x.0 + y * v).powi(3) + a * u * u / (y + x.0 * u).powi(3)),
        )
    }
}
