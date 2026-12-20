//! Finite retrospective ranking. No safety classifier or chemical approval is provided.
pub mod envelope;
use anyhow::{ensure, Result};
use solventiq_crystallization::cooling;

/// All four site decisions and a qualified temperature envelope are mandatory.
/// Unknowns and invalid limits fail closed. Evidence must be specific to the
/// process, material, concentration, form, equipment and intended use.
#[derive(Default, Clone, Copy, Debug)]
pub struct Eligibility {
    pub safety: Option<bool>,
    pub compatibility: Option<bool>,
    pub environmental: Option<bool>,
    pub site: Option<bool>,
    pub kelvin: Option<(f64, f64)>,
}
impl Eligibility {
    pub fn permits(&self, cold: f64, hot: f64) -> bool {
        self.kelvin.is_some_and(|(lo, hi)| {
            lo > 0. && lo <= cold && cold < hot && hot <= hi && hi.is_finite()
        }) && [
            self.safety,
            self.compatibility,
            self.environmental,
            self.site,
        ]
        .iter()
        .all(|&x| x == Some(true))
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Objective {
    recovery: f64,
    charge: Option<f64>,
    feed_charge: f64,
}
impl Objective {
    /// x values in mole fraction and molar masses in g/mol, saturated one-mole feed.
    pub fn new(hot: f64, cold: f64, solvent_mw: f64, solute_mw: f64) -> Result<Self> {
        let b = cooling(hot, cold, 1., 1.)?;
        let charge = b.solvent_per_product(solvent_mw, solute_mw)?;
        let feed_charge = b.primary_mol * solvent_mw / solute_mw;
        ensure!(feed_charge.is_finite() && feed_charge > 0.);
        Ok(Self {
            recovery: b.recovery,
            charge,
            feed_charge,
        })
    }
    /// Propagate only uncertainty on cold log10 x. At or above hot, no solid forms.
    pub fn conservative(
        hot: f64,
        log_cold: f64,
        radius: f64,
        solvent_mw: f64,
        solute_mw: f64,
    ) -> Result<Self> {
        ensure!(radius.is_finite() && radius >= 0. && log_cold.is_finite() && log_cold < 0.);
        let upper = log_cold + radius;
        let x = if upper >= hot.log10() {
            hot
        } else {
            10f64.powf(upper)
        };
        Self::new(hot, x, solvent_mw, solute_mw)
    }
    pub fn recovery(self) -> f64 {
        self.recovery
    }
    pub fn charge(self) -> Option<f64> {
        self.charge
    }
    fn dominates(self, other: Self) -> bool {
        match (self.charge, other.charge) {
            (Some(x), Some(y)) => {
                self.recovery >= other.recovery
                    && x <= y
                    && (self.recovery > other.recovery || x < y)
            }
            _ => false,
        }
    }
}
#[derive(Clone, Copy)]
pub enum Criterion {
    MinimumCharge,
    MaximumRecovery,
    HotOnly,
}
/// Domain for ranking. The retrospective case conveys no approval and must only
/// be used for comparing historical data. Site decisions are per candidate.
pub enum Domain<'a> {
    HistoricalOnly,
    Site {
        eligibility: &'a [Eligibility],
        cold_k: f64,
        hot_k: f64,
    },
}
/// Return candidate indices best first, or an empty selection if infeasible.
/// HotOnly is an ungated historical control and is forbidden in site mode.
pub fn rank(
    c: &[(&str, Objective)],
    floor: f64,
    criterion: Criterion,
    domain: Domain<'_>,
) -> Result<Vec<usize>> {
    ensure!(floor > 0. && floor <= 1.);
    if let Domain::Site { eligibility, .. } = domain {
        ensure!(eligibility.len() == c.len() && !matches!(criterion, Criterion::HotOnly));
    }
    let mut indices = Vec::new();
    for (i, (_, o)) in c.iter().enumerate() {
        if let Domain::Site {
            eligibility,
            cold_k,
            hot_k,
        } = domain
        {
            if !eligibility[i].permits(cold_k, hot_k) {
                continue;
            }
        }
        if matches!(criterion, Criterion::HotOnly) || (o.recovery >= floor && o.charge.is_some()) {
            indices.push(i);
        }
    }
    let value = |i: usize| match criterion {
        Criterion::HotOnly => c[i].1.feed_charge,
        Criterion::MinimumCharge => c[i].1.charge.unwrap(),
        Criterion::MaximumRecovery => -c[i].1.recovery,
    };
    indices.sort_by(|&a, &b| {
        value(a)
            .total_cmp(&value(b))
            .then_with(|| c[a].0.cmp(c[b].0))
    });
    Ok(indices)
}
/// Historical frontier only. Retains tied objective points and excludes no-product cases.
pub fn historical_pareto(c: &[(&str, Objective)]) -> Vec<usize> {
    (0..c.len())
        .filter(|&i| c[i].1.charge.is_some() && !c.iter().any(|(_, o)| o.dominates(c[i].1)))
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> [(&'static str, Objective); 4] {
        [
            ("B", Objective::new(0.25, 0.10, 50., 200.).unwrap()),
            ("A", Objective::new(0.25, 0.10, 50., 200.).unwrap()),
            ("C", Objective::new(0.25, 0.12, 60., 200.).unwrap()),
            ("D", Objective::new(0.25, 0.30, 10., 200.).unwrap()),
        ]
    }
    #[test]
    fn balances_and_ties() {
        let c = data();
        assert!((c[0].1.charge().unwrap() - 1.125).abs() < 1e-12);
        assert_eq!(historical_pareto(&c), vec![0, 1]);
        assert_eq!(
            rank(&c, 0.6, Criterion::MinimumCharge, Domain::HistoricalOnly).unwrap(),
            vec![1, 0]
        );
        assert!(
            rank(&c, 0.9, Criterion::MinimumCharge, Domain::HistoricalOnly)
                .unwrap()
                .is_empty()
        );
        assert!(rank(
            &c,
            f64::NAN,
            Criterion::MinimumCharge,
            Domain::HistoricalOnly
        )
        .is_err());
    }
    #[test]
    fn safety_required() {
        let c = data();
        let mut gates = [Eligibility::default(); 4];
        let good = Eligibility {
            safety: Some(true),
            compatibility: Some(true),
            environmental: Some(true),
            site: Some(true),
            kelvin: Some((280., 350.)),
        };
        let run = |g: &[Eligibility]| {
            rank(
                &c,
                0.5,
                Criterion::MinimumCharge,
                Domain::Site {
                    eligibility: g,
                    cold_k: 290.,
                    hot_k: 320.,
                },
            )
            .unwrap()
        };
        assert!(run(&gates).is_empty());
        gates[0] = good;
        gates[1] = Eligibility {
            site: Some(false),
            ..good
        };
        gates[2] = Eligibility {
            compatibility: None,
            ..good
        };
        assert_eq!(run(&gates), vec![0]);
        assert!(!good.permits(275., 300.));
        assert!(!good.permits(301., 300.));
        assert!(!Eligibility {
            environmental: None,
            ..good
        }
        .permits(290., 320.));
        assert!(!Eligibility {
            safety: Some(false),
            ..good
        }
        .permits(290., 320.));
        assert!(rank(
            &c,
            0.5,
            Criterion::HotOnly,
            Domain::Site {
                eligibility: &gates,
                cold_k: 290.,
                hot_k: 320.
            }
        )
        .is_err());
    }
    #[test]
    fn uncertainty_and_domain() {
        assert!(Objective::new(1., 0.3, 10., 10.).is_err());
        assert!(Objective::new(0.9, 0.3, -1., 10.).is_err());
        assert!(Objective::conservative(0.25, -1., -0.1, 50., 200.).is_err());
        let a = Objective::conservative(0.25, -1., 0.1, 50., 200.).unwrap();
        assert!(a.recovery() < data()[0].1.recovery());
        assert!(a.charge().unwrap() > data()[0].1.charge().unwrap());
        assert_eq!(
            Objective::conservative(0.25, -1., 1.2, 50., 200.)
                .unwrap()
                .charge(),
            None
        );
    }
}
