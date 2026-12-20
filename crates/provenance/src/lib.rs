//! SHA-256 byte fingerprints and atomic local manifests.
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint {
    pub bytes: u64,
    pub sha256: String,
}

impl Fingerprint {
    pub fn read(reader: &mut impl io::Read) -> Result<Self> {
        let mut hasher = Sha256::new();
        let bytes = io::copy(reader, &mut hasher)?;
        Ok(Self {
            bytes,
            sha256: format!("{:x}", hasher.finalize()),
        })
    }
    pub fn file(path: &Path) -> Result<Self> {
        Self::read(&mut File::open(path).with_context(|| path.display().to_string())?)
    }
    pub fn verify(&self, path: &Path) -> Result<()> {
        ensure!(
            Self::file(path)? == *self,
            "size or digest mismatch for {}",
            path.display()
        );
        Ok(())
    }
}

/// A sequence of length-prefixed bytes, independent of quoting and record terminator.
pub fn row_digest<'a>(fields: impl IntoIterator<Item = &'a [u8]>) -> [u8; 32] {
    let mut hash = Sha256::new();
    for field in fields {
        hash.update((field.len() as u64).to_be_bytes());
        hash.update(field);
    }
    hash.finalize().into()
}

pub fn json_atomic(path: &Path, value: &impl Serialize) -> Result<()> {
    let temp = path.with_extension(format!("json.{}.partial", std::process::id()));
    let mut file = File::create(&temp)?;
    serde_json::to_writer_pretty(&mut file, value)?;
    file.write_all(b"\n")?;
    file.sync_all()?;
    fs::rename(temp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_hash_and_encoding() {
        assert_eq!(
            Fingerprint::read(&mut b"abc".as_slice()).unwrap().sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_ne!(
            row_digest([b"ab".as_slice(), b"c"]),
            row_digest([b"a".as_slice(), b"bc"])
        );
    }
}
