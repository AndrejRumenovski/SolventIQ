//! Explicit data contracts. Nulls mean unknown, never zero.
use anyhow::{bail, ensure, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MolecularIdentity {
    pub smiles: String,
    pub inchi_key: Option<String>,
    pub registry_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Publication {
    pub doi: String,
    pub citation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Protocol {
    pub doi: String,
    pub method: String,
    pub solubility_type: String,
    pub pressure_kpa: Option<f64>,
    pub equilibration_h: Option<f64>,
    pub replicates: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolidForm {
    pub doi: String,
    pub solute_smiles: String,
    pub label: Option<String>,
    pub form_type: String,
    pub phase_control: String,
    pub phase_change: String,
    pub melting_k: Option<f64>,
    pub fusion_j_mol: Option<f64>,
    pub melting_method: String,
    pub fusion_source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermodynamicProperty {
    pub doi: String,
    pub block: u64,
    pub row: u64,
    pub prop_number: u64,
    pub components: Vec<MolecularIdentity>,
    pub property: String,
    pub original_unit: String,
    pub value: f64,
    pub temperature_k: Option<f64>,
    pub pressure_pa: Option<f64>,
    pub method: Option<String>,
    pub phase: Option<String>,
    pub uncertainty: Option<f64>,
    pub uncertainty_type: Option<String>,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Basis {
    Mass,
    Mole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mixture {
    pub solvent_b: String,
    pub basis: Basis,
    pub fraction_a: f64,
    pub fraction_b: f64,
    pub endpoint: bool,
}
/// Raw SMILES retain full stereochemical, salt and component information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Measurement {
    pub solute: String,
    pub solvent_a: String,
    pub mixture: Option<Mixture>,
    pub temperature_k: f64,
    pub x: f64,
    pub doi: String,
    pub form_label: Option<String>,
}
pub const FRACTION_SUM_TOLERANCE: f64 = 1e-8;
impl Measurement {
    pub fn validate(&self) -> Result<()> {
        ensure!(!self.doi.trim().is_empty(), "missing source");
        ensure!(
            !self.solute.trim().is_empty() && !self.solvent_a.trim().is_empty(),
            "missing SMILES"
        );
        ensure!(
            self.temperature_k.is_finite() && self.temperature_k > 0.,
            "nonpositive or nonfinite temperature"
        );
        ensure!(
            self.x > 0. && self.x < 1.,
            "solute mole fraction outside (0,1)"
        );
        if let Some(m) = &self.mixture {
            ensure!(
                !m.solvent_b.trim().is_empty() && self.solvent_a != m.solvent_b,
                "missing or identical second solvent"
            );
            let (a, b) = (m.fraction_a, m.fraction_b);
            ensure!(
                (0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b),
                "fraction outside [0,1]"
            );
            ensure!(
                (a + b - 1.).abs() <= FRACTION_SUM_TOLERANCE,
                "composition does not close"
            );
            ensure!(
                if m.endpoint {
                    (a == 0. && b == 1.) || (a == 1. && b == 0.)
                } else {
                    a > 0. && a < 1. && b > 0. && b < 1.
                },
                "inconsistent endpoint flag"
            );
        }
        Ok(())
    }
}

/// Limited, dimension-aware normalization. Composition or density conversions
/// cannot be inferred from the unit name.
pub fn normalize(value: f64, unit: &str) -> Result<(f64, &'static str)> {
    let (v, u) = match unit {
        "K" => (value, "K"),
        "degC" => (value + 273.15, "K"),
        "Pa" => (value, "Pa"),
        "kPa" => (value * 1000., "Pa"),
        "kJ/mol" => (value * 1000., "J/mol"),
        "J/mol" => (value, "J/mol"),
        "mole_fraction" => (value, "mole_fraction"),
        _ => bail!("unsupported or ambiguous unit {unit}"),
    };
    ensure!(
        v.is_finite()
            && (u != "K" || v > 0.)
            && (u != "Pa" || v >= 0.)
            && (u != "mole_fraction" || (0.0..=1.0).contains(&v)),
        "invalid {u} value"
    );
    Ok((v, u))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversion_checks() {
        assert_eq!(normalize(0.0, "degC").unwrap(), (273.15, "K"));
        assert_eq!(normalize(15.5, "kJ/mol").unwrap(), (15500., "J/mol"));
        assert_eq!(normalize(101.3, "kPa").unwrap(), (101300., "Pa"));
        for (v, u) in [
            (1., "mol/L"),
            (1., "g/100g"),
            (-273.15, "degC"),
            (f64::NAN, "K"),
            (f64::MAX, "kPa"),
        ] {
            assert!(normalize(v, u).is_err());
        }
    }
}
