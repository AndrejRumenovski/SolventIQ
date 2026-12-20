//! Versioned research descriptors. Only source identity, form label, protocol
//! and publication together can identify a reported material. Neither a
//! fingerprint nor a structure identifier identifies its solid state.
use anyhow::{ensure, Result};
use chematic::{chem, core, fp, smiles};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Features {
    /// g/mol, heavy atom count, HBD, HBA, Å² (S,P included), Crippen logP, rotors, charge in e.
    pub descriptors: [f64; 8],
    /// Chematic ECFP4, little-endian words. Not a canonical identifier.
    pub fingerprint: [u64; 32],
}
impl Features {
    /// Jaccard of bit sets. An empty union is scored zero.
    pub fn tanimoto(&self, b: &Self) -> f64 {
        let (mut intersection, mut union) = (0, 0);
        for (&x, &y) in self.fingerprint.iter().zip(&b.fingerprint) {
            intersection += (x & y).count_ones();
            union += (x | y).count_ones();
        }
        if union == 0 {
            0.
        } else {
            f64::from(intersection) / f64::from(union)
        }
    }
}
/// One unannotated SMILES, all fragments retained. Checks syntax and
/// valence. The graph is not proof of chemical identity or phase.
pub fn graph(s: &str) -> Result<core::Molecule> {
    ensure!(
        !s.is_empty()
            && s.is_ascii()
            && !s.contains(char::is_whitespace)
            && !s.contains('*')
            && !s.split('.').any(str::is_empty),
        "expected a single explicit SMILES without annotations"
    );
    let m = smiles::parse(s)?;
    ensure!(m.atom_count() > 0, "empty graph");
    let violations = core::validate_valence(&m);
    ensure!(violations.is_empty(), "valence warning: {:?}", violations);
    Ok(m)
}
pub fn features(smiles: &str) -> Result<Features> {
    from_graph(&graph(smiles)?)
}
pub fn from_graph(m: &core::Molecule) -> Result<Features> {
    let descriptors = [
        chem::molecular_weight(m),
        chem::heavy_atom_count(m) as f64,
        chem::hbd_count(m) as f64,
        chem::hba_count(m) as f64,
        chem::tpsa(m),
        chem::logp_crippen(m),
        chem::rotatable_bond_count(m) as f64,
        chem::formal_charge_sum(m) as f64,
    ];
    ensure!(
        descriptors.iter().all(|x| x.is_finite()) && descriptors[0] > 0.,
        "invalid descriptor"
    );
    let f = fp::ecfp4(m).to_le_bytes();
    let fingerprint =
        std::array::from_fn(|i| u64::from_le_bytes(f[8 * i..8 * i + 8].try_into().unwrap()));
    Ok(Features {
        descriptors,
        fingerprint,
    })
}
/// For a manual alias-review queue only. Never replace the input string.
pub fn candidate(s: &str) -> Result<String> {
    Ok(smiles::canonical_smiles_with_limits(
        &graph(s)?,
        &smiles::CanonicalizationLimits {
            max_search_nodes: Some(100_000),
            max_automorphism_tests: Some(1_000_000),
        },
    )?)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Material<'a> {
    pub source: &'a str,
    pub input_smiles: &'a str,
    /// Source-local solid label. None means unresolved.
    pub form: Option<&'a str>,
}
