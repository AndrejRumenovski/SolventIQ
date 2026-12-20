//! Shared deterministic grouping for the P1 and P2 experiments.
use anyhow::{ensure, Result};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
pub const PURE: &str = "data/raw/22648301/BigSolDBv2.2.csv";
pub const MIX: &str = "data/raw/18660057/MixtureSolDB.csv";
pub fn fold(key: &str) -> u64 {
    u64::from_be_bytes(Sha256::digest(key.as_bytes())[..8].try_into().unwrap()) % 5
}
#[derive(Default)]
pub struct Components {
    parent: BTreeMap<String, String>,
    articles: BTreeMap<String, String>,
}
impl Components {
    pub fn key<'a>(&'a self, mut s: &'a str) -> &'a str {
        while let Some(p) = self.parent.get(s) {
            s = p;
        }
        s
    }
    pub fn add(&mut self, solute: &str, doi: &str) {
        if let Some(first) = self.articles.get(doi) {
            let (a, b) = (self.key(first), self.key(solute));
            if a != b {
                self.parent.insert(a.max(b).into(), a.min(b).into());
            }
        } else {
            self.articles.insert(doi.into(), solute.into());
        }
    }
    pub fn read_pure() -> Result<Self> {
        let mut out = Self::default();
        let mut r = csv::Reader::from_path(PURE)?;
        ensure!(
            r.headers()?.get(12) == Some("Source") && r.headers()?.get(0) == Some("SMILES_Solute"),
            "Bad schema"
        );
        for row in r.records() {
            let row = row?;
            let doi = row[12].trim().to_lowercase();
            ensure!(!doi.is_empty() && !row[0].is_empty());
            out.add(&row[0], &doi);
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transitive() {
        let mut c = Components::default();
        for (s, d) in [("z", "1"), ("x", "2"), ("z", "2"), ("a", "1")] {
            c.add(s, d);
        }
        assert_eq!(c.key("x"), "a");
        assert_eq!(c.key("y"), "y");
    }
    #[test]
    fn known_fold() {
        assert_eq!(fold("abc"), 0xba7816bf8f01cfea_u64 % 5);
    }
}
