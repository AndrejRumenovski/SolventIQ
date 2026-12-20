//! Closed, non-reactive equilibrium mass balance with one fixed unsolvated solid.
//! Equations and scope in research/crystallization/crystallization_science_review.md.
use anyhow::{ensure, Result};

#[derive(Debug, Clone, Copy)]
pub struct Balance {
    pub feed_mol: f64,
    pub primary_mol: f64,
    pub added_mol: f64,
    pub final_dissolved_mol: f64,
    pub crystal_mol: f64,
    /// Negative for an undersaturated final solution.
    pub signed_potential: f64,
    /// Nonnegative equilibrium fraction, excluding workup and kinetic effects.
    pub recovery: f64,
}

fn positive(v: f64) -> Result<f64> {
    ensure!(
        v.is_finite() && v > 0.,
        "expected finite, positive quantity"
    );
    Ok(v)
}

/// Saturated moles of solute per mole of total solvent, pure or binary.
pub fn ratio(x: f64) -> Result<f64> {
    ensure!(x > 0. && x < 1., "invalid solute mole fraction");
    positive(x / (1. - x))
}

impl Balance {
    /// Gross charge per product mass (kg/kg). Both molar masses in g/mol.
    /// Returns None if no product. Use mixture_solvent_per_product if adding solvent.
    pub fn solvent_per_product(&self, primary_mw: f64, solute_mw: f64) -> Result<Option<f64>> {
        ensure!(
            self.added_mol == 0.,
            "added solvent needs separate molar mass"
        );
        self.mixture_solvent_per_product(primary_mw, primary_mw, solute_mw)
    }
    pub fn mixture_solvent_per_product(
        &self,
        primary_mw: f64,
        added_mw: f64,
        solute_mw: f64,
    ) -> Result<Option<f64>> {
        let mass = positive(
            self.primary_mol * positive(primary_mw)? + self.added_mol * positive(added_mw)?,
        )?;
        positive(solute_mw)?;
        if self.crystal_mol == 0. {
            return Ok(None);
        }
        Ok(Some(positive(
            mass / positive(self.crystal_mol * solute_mw)?,
        )?))
    }
}

/// Loading is the initial dissolved solute/solvent mole ratio relative to saturation.
/// The caller is responsible for supplying an admissible temperature window.
pub fn cooling(hot_x: f64, cold_x: f64, feed_mol: f64, loading: f64) -> Result<Balance> {
    antisolvent(hot_x, cold_x, feed_mol, loading, 1.)
}

/// Final solubility must be measured or evaluated at this final temperature and
/// solvent-only mole fraction of primary solvent. Added stream is pure second solvent.
pub fn antisolvent(
    initial_x: f64,
    final_x: f64,
    feed_mol: f64,
    loading: f64,
    primary_fraction: f64,
) -> Result<Balance> {
    ensure!(loading > 0. && loading <= 1., "loading must be in (0,1]");
    ensure!(
        primary_fraction > 0. && primary_fraction <= 1.,
        "invalid solvent fraction"
    );
    let q_start = positive(ratio(initial_x)? * loading)?;
    let q_end = ratio(final_x)?;
    let primary_mol = positive(positive(feed_mol)? / q_start)?;
    let added_mol = if primary_fraction == 1. {
        0.
    } else {
        positive(primary_mol * (1. - primary_fraction) / primary_fraction)?
    };
    let limit = positive(q_start * primary_fraction)?;
    // Subtract before dividing to retain fractional recovery near saturation.
    let signed_potential = (limit - q_end) / limit;
    ensure!(signed_potential.is_finite(), "capacity ratio overflow");
    let recovery = signed_potential.max(0.);
    let crystal_mol = feed_mol * recovery;
    let final_dissolved_mol = positive((primary_mol + added_mol) * q_end)?.min(feed_mol);
    ensure!(
        recovery == 0. || crystal_mol > 0.,
        "crystal amount underflow"
    );
    Ok(Balance {
        feed_mol,
        primary_mol,
        added_mol,
        final_dissolved_mol,
        crystal_mol,
        signed_potential,
        recovery,
    })
}

/// Convert initial solvent-only mass fraction to mole fraction. Both molecular
/// masses must refer to the same mass unit per mole.
pub fn primary_mole_fraction(w: f64, primary_mw: f64, added_mw: f64) -> Result<f64> {
    ensure!(w > 0. && w <= 1., "invalid primary mass fraction");
    let a = positive(w / positive(primary_mw)?)?;
    let b = (1. - w) / positive(added_mw)?;
    let f = positive(a / (a + b))?;
    ensure!(w == 1. || f < 1., "loss of composition resolution");
    Ok(f)
}

/// Piecewise log-x vs reciprocal kelvin. Strict interpolation only. Preserve
/// observed reversals, reject duplicate or unordered temperatures.
pub fn interpolate(curve: &[(f64, f64)], query_k: f64) -> Result<f64> {
    ensure!(curve.len() >= 2, "two or more observations required");
    positive(query_k)?;
    for &(t, x) in curve {
        positive(t)?;
        ratio(x)?;
    }
    ensure!(
        curve.windows(2).all(|w| w[0].0 < w[1].0),
        "unsorted or duplicate temperatures"
    );
    ensure!(
        curve[0].0 <= query_k && query_k <= curve[curve.len() - 1].0,
        "extrapolation"
    );
    let i = curve.partition_point(|a| a.0 < query_k);
    let (b, y) = curve[i];
    if b == query_k {
        return Ok(y);
    }
    let (a, x) = curve[i - 1];
    let weight = positive(((query_k - a) / query_k) * (b / (b - a)))?;
    ensure!(weight <= 1., "interpolation precision failure");
    let z = ((1. - weight) * x.ln() + weight * y.ln()).exp();
    ratio(z)?;
    Ok(z)
}

/// Signed equilibrium change when the hot and cold log10 x inputs vary
/// independently within a symmetric deterministic error box. No kinetic model.
pub fn recovery_bounds(
    hot_x: f64,
    cold_x: f64,
    loading: f64,
    log10_error: f64,
) -> Result<(f64, f64)> {
    ensure!(
        log10_error.is_finite() && log10_error >= 0.,
        "invalid error radius"
    );
    let scale = positive(10f64.powf(log10_error))?;
    Ok((
        cooling(hot_x / scale, cold_x * scale, 1., loading)?.signed_potential,
        cooling(hot_x * scale, cold_x / scale, 1., loading)?.signed_potential,
    ))
}

/// Simplified positive heat removal in joules using an effective heat capacity
/// for the whole batch and a positive heat of crystallization released per mole.
pub fn cooling_heat_j(
    batch_cp_j_k: f64,
    drop_k: f64,
    crystals_mol: f64,
    released_j_mol: f64,
) -> Result<f64> {
    ensure!(
        crystals_mol.is_finite()
            && crystals_mol >= 0.
            && released_j_mol.is_finite()
            && released_j_mol >= 0.,
        "expected nonnegative amount and heat release"
    );
    positive(positive(batch_cp_j_k)? * positive(drop_k)? + crystals_mol * released_j_mol)
}
