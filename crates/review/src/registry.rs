//! Only embedded, versioned calculation profiles can be selected.
//! Snapshots carry the identifier. No executable or weights are loaded from user files.
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum Curve {
    #[default]
    #[serde(rename = "local-logx/1")]
    Kelvin,
    #[serde(rename = "local-reciprocal-logx/1")]
    Reciprocal,
}
#[derive(Serialize)]
pub struct Profile {
    pub id: Curve,
    pub label: &'static str,
    pub target: &'static str,
    pub domain: &'static str,
    pub features: &'static str,
    pub preprocessing: &'static str,
    pub training_manifest: &'static str,
    pub training_configuration: &'static str,
    pub format: &'static str,
    pub historical_cold_mae: f64,
    pub evidence: &'static str,
    pub performance: &'static str,
    pub rights: &'static str,
    pub limits: &'static str,
}
impl Curve {
    pub fn profile(self) -> Profile {
        Profile{id:self,label:if self==Self::Kelvin{"Linear in T"}else{"Linear in 1/T"},
 target:"log10 solute mole fraction",domain:"Reviewed single solvent and unchanged solid. Measured or bracketed endpoints only.",
 features:if self==Self::Kelvin{"absolute K"}else{"reciprocal K"},
 preprocessing:"K or degC to K. x or g/kg solvent to x. Adjacent distinct anchors.",
 training_manifest:"No fitted weights. Project source digests and candidate rows in export.",
 training_configuration:"Use adjacent anchors. Exact readings take precedence.",
 format:"solventiq/review/1 JSON curve field",
 historical_cold_mae:if self==Self::Kelvin{0.0661}else{0.0735},
 evidence:"benchmarks/phase_2/final/external.json (665 historical cold extrapolations, 151 articles)",
 performance:"benchmarks/phase_4bcd/kernels.csv",
 rights:"Embedded equations. User must have rights to project records.",
 limits:"Extrapolation is diagnostic only. No calibrated interval, phase prediction or automated recommendation."}
    }
    pub fn load(config: &serde_json::Value) -> Result<Self> {
        ensure!(
            config["schema"] == "solventiq/review/1",
            "Unsupported review version"
        );
        match config.get("curve") {
            Some(id) => Ok(serde_json::from_value(id.clone())?),
            None => Ok(Self::default()),
        }
    }
    pub fn fraction(self, linear_fraction: f64, high_k: f64, k: f64) -> f64 {
        match self {
            Self::Kelvin => linear_fraction,
            Self::Reciprocal => linear_fraction * (high_k / k),
        }
    }
}
pub fn profiles() -> [Profile; 2] {
    [Curve::Kelvin.profile(), Curve::Reciprocal.profile()]
}

/// Portable profiles are a selector for compiled equations, never executable files.
pub fn portable(curve: Curve) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec_pretty(
        &serde_json::json!({"format":"solventiq/profile/1","model":curve.profile()}),
    )?)
}
pub fn import(bytes: &[u8]) -> Result<Curve> {
    ensure!(bytes.len() <= 16384, "Profile exceeds 16 KiB");
    for p in profiles() {
        if portable(p.id)? == bytes {
            return Ok(p.id);
        }
    }
    anyhow::bail!(
        "Unrecognized, altered or incompatible profile. Use a file exported by this version."
    )
}
