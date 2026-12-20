//! Inspect archives without extracting files. Report member ordinals as exposed by each reader.
use anyhow::{ensure, Result};
use flate2::read::MultiGzDecoder;
use serde::Serialize;
use solventiq_provenance::Fingerprint;
use std::{fs::File, io::Read, path::Path};
#[derive(Serialize)]
pub struct Member {
    pub ordinal: usize,
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
}

fn member(mut r: impl Read, ordinal: usize, name: String, expected: u64) -> Result<Member> {
    let Fingerprint { bytes, sha256 } = Fingerprint::read(&mut r)?;
    ensure!(bytes == expected, "size mismatch in {name}");
    Ok(Member {
        ordinal,
        name,
        bytes,
        sha256,
    })
}

pub fn inspect(file: &Path, mut emit: impl FnMut(Member) -> Result<()>) -> Result<()> {
    let f = File::open(file)?;
    if file.extension().is_some_and(|s| s == "zip") {
        let mut zip = zip::ZipArchive::new(f)?;
        for i in 0..zip.len() {
            let mut item = zip.by_index(i)?;
            if !item.is_file() {
                continue;
            }
            let name = item.name().to_owned();
            let size = item.size();
            emit(member(&mut item, i + 1, name, size)?)?;
        }
    } else {
        let mut tar = tar::Archive::new(MultiGzDecoder::new(f));
        for (i, item) in tar.entries()?.enumerate() {
            let mut item = item?;
            if !item.header().entry_type().is_file() {
                continue;
            }
            let name = item.path()?.display().to_string();
            let size = item.size();
            emit(member(&mut item, i + 1, name, size)?)?;
        }
        // Consume the gzip trailer to verify CRC.
        std::io::copy(&mut tar.into_inner(), &mut std::io::sink())?;
    }
    Ok(())
}
