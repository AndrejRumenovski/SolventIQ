//! Conservative equilibrium screening for externally reviewed inputs.
//! The rectangle is a caller-supplied simultaneous envelope. It has no
//! probability interpretation by itself. One solid, one liquid, no solvent
//! evaporation or incorporation, no entrainment. See research/phase_2/methods.md.
use super::{cooling, ensure, Eligibility, Result};

#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub eligibility: Eligibility,
    pub cold_k: f64,
    pub hot_k: f64,
    pub phase_verified: Option<bool>,
    pub identity_verified: Option<bool>,
    pub equilibrium_verified: Option<bool>,
    pub in_domain: Option<bool>,
    /// Inclusive bounds on solute mole fractions in the solution.
    pub hot_x: [f64; 2],
    pub cold_x: [f64; 2],
    /// Relative to the hot saturated solute-to-solvent mole ratio.
    pub loading: [f64; 2],
    pub solvent_g_mol: f64,
    pub solute_g_mol: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reason {
    Site,
    Identity,
    Domain,
    Phase,
    Equilibrium,
    Recovery,
    Inventory,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub recovery: [f64; 2],
    pub gross_kg_per_kg_product_max: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Assessment {
    Abstain(Reason),
    WithinLimits(Bounds),
}
/// A price scenario for fresh solvent makeup only, excluding processing,
/// losses outside the supplied fraction and recycling costs.
impl Bounds {
    pub fn makeup_cost(self, recycled_fraction: f64, price_per_kg: f64) -> Result<f64> {
        ensure!((0.0..=1.0).contains(&recycled_fraction));
        ensure!(price_per_kg.is_finite() && price_per_kg >= 0.);
        let v = self.gross_kg_per_kg_product_max * (1. - recycled_fraction) * price_per_kg;
        ensure!(v.is_finite() && v >= 0.);
        Ok(v)
    }
}
impl Case {
    /// Recovery rises with loading and hot x and falls with cold x.
    /// Gross mass per product is proportional to 1/(loading*q_hot - q_cold)
    /// when recovery is positive, with q=x/(1-x). Thus only two corners
    /// are needed. Invalid numerical inputs are errors, missing proof
    /// produces abstention. Passing limits does not authorize plant use.
    pub fn assess(self, floor: f64, inventory_limit: f64) -> Result<Assessment> {
        use Assessment::Abstain;
        ensure!(floor > 0. && floor <= 1. && inventory_limit.is_finite() && inventory_limit > 0.);
        ensure!(self.cold_k > 0. && self.hot_k.is_finite() && self.hot_k > self.cold_k);
        for [l, h] in [self.hot_x, self.cold_x] {
            ensure!(l > 0. && l <= h && h < 1., "invalid mole fraction interval");
        }
        ensure!(
            self.loading[0] > 0. && self.loading[0] <= self.loading[1] && self.loading[1] <= 1.
        );
        for mass in [self.solvent_g_mol, self.solute_g_mol] {
            ensure!(mass > 0. && mass.is_finite());
        }
        if !self.eligibility.permits(self.cold_k, self.hot_k) {
            return Ok(Abstain(Reason::Site));
        }
        for (verified, reason) in [
            (self.identity_verified, Reason::Identity),
            (self.in_domain, Reason::Domain),
            (self.phase_verified, Reason::Phase),
            (self.equilibrium_verified, Reason::Equilibrium),
        ] {
            if verified != Some(true) {
                return Ok(Abstain(reason));
            }
        }
        let low = cooling(self.hot_x[0], self.cold_x[1], 1., self.loading[0])?;
        if low.recovery < floor {
            return Ok(Abstain(Reason::Recovery));
        }
        let high = cooling(self.hot_x[1], self.cold_x[0], 1., self.loading[1])?;
        let Some(gross) = low.solvent_per_product(self.solvent_g_mol, self.solute_g_mol)? else {
            return Ok(Abstain(Reason::Recovery));
        };
        if gross > inventory_limit {
            return Ok(Abstain(Reason::Inventory));
        }
        Ok(Assessment::WithinLimits(Bounds {
            recovery: [low.recovery, high.recovery],
            gross_kg_per_kg_product_max: gross,
        }))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn case() -> Case {
        Case {
            eligibility: Eligibility {
                safety: Some(true),
                compatibility: Some(true),
                environmental: Some(true),
                site: Some(true),
                kelvin: Some((270., 360.)),
            },
            cold_k: 280.,
            hot_k: 320.,
            phase_verified: Some(true),
            identity_verified: Some(true),
            equilibrium_verified: Some(true),
            in_domain: Some(true),
            hot_x: [0.10, 0.12],
            cold_x: [0.01, 0.02],
            loading: [0.8, 1.],
            solvent_g_mol: 50.,
            solute_g_mol: 150.,
        }
    }
    #[test]
    fn corners_and_conservation() {
        let c = case();
        let Assessment::WithinLimits(b) = c.assess(0.7, 10.).unwrap() else {
            panic!()
        };
        for h in [0.10, 0.11, 0.12] {
            for t in [0.01, 0.015, 0.02] {
                for l in [0.8, 0.9, 1.] {
                    let r = cooling(h, t, 1., l).unwrap();
                    assert!(r.recovery >= b.recovery[0] && r.recovery <= b.recovery[1]);
                    assert!((r.final_dissolved_mol + r.crystal_mol - 1.).abs() < 1e-13);
                    assert!(
                        r.solvent_per_product(50., 150.).unwrap().unwrap()
                            <= b.gross_kg_per_kg_product_max
                    );
                }
            }
        }
        let expected = 1. / (3. * (0.8 / 9. - 1. / 49.));
        assert!((b.gross_kg_per_kg_product_max - expected).abs() < 1e-12);
        assert!((b.makeup_cost(0.5, 2.).unwrap() - expected).abs() < 1e-12);
        assert!(b.makeup_cost(-0.1, 2.).is_err());
    }
    #[test]
    fn guardrails() {
        for (c, r) in [
            (
                Case {
                    phase_verified: None,
                    ..case()
                },
                Reason::Phase,
            ),
            (
                Case {
                    in_domain: Some(false),
                    ..case()
                },
                Reason::Domain,
            ),
            (
                Case {
                    eligibility: Eligibility::default(),
                    ..case()
                },
                Reason::Site,
            ),
            (
                Case {
                    equilibrium_verified: None,
                    ..case()
                },
                Reason::Equilibrium,
            ),
            (
                Case {
                    identity_verified: None,
                    ..case()
                },
                Reason::Identity,
            ),
        ] {
            assert_eq!(c.assess(0.7, 10.).unwrap(), Assessment::Abstain(r));
        }
    }
    #[test]
    fn exclusions() {
        assert_eq!(
            case().assess(0.99, 10.).unwrap(),
            Assessment::Abstain(Reason::Recovery)
        );
        assert_eq!(
            case().assess(0.70, 1.).unwrap(),
            Assessment::Abstain(Reason::Inventory)
        );
        assert!(Case {
            loading: [1., 0.5],
            ..case()
        }
        .assess(0.7, 10.)
        .is_err());
        assert!(Case {
            cold_x: [f64::NAN, 0.01],
            ..case()
        }
        .assess(0.7, 10.)
        .is_err());
    }
}
