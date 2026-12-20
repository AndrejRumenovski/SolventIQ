//! Independently verify content before assembling the campaign inventory.
use anyhow::{bail, ensure, Result};
use serde_json::{json, Value as V};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap as Map,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};
fn scan(dir: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
    for item in fs::read_dir(dir)? {
        let item = item?;
        let path = item.path();
        if path.file_name().unwrap().to_string_lossy().starts_with('.') {
            continue;
        }
        if item.file_type()?.is_dir() {
            scan(&path, paths)?;
        } else {
            ensure!(item.file_type()?.is_file());
            ensure!(
                !path.to_string_lossy().ends_with(".part"),
                "unfinished {}",
                path.display()
            );
            paths.push(path);
        }
    }
    Ok(())
}
fn main() -> Result<()> {
    let mut paths = vec![];
    scan(Path::new("data/raw"), &mut paths)?;
    paths.sort();
    let base: V = serde_json::from_reader(File::open(
        "research/datasets/acquisition/acquisition_manifest.json",
    )?)?;
    let mut records = vec![];
    let mut checks = String::new();
    let mut counts = Map::<String, (usize, u64)>::new();
    for path in paths {
        let p = path.to_str().unwrap();
        let parts = p.split('/').collect::<Vec<_>>();
        let leaf = path.file_name().unwrap().to_str().unwrap();
        let mut h = Sha256::new();
        let bytes = std::io::copy(&mut File::open(&path)?, &mut h)?;
        let hash = format!("{:x}", h.finalize());
        checks.push_str(&format!("{hash}  {p}\n"));
        let (mut id, mut label) = (parts[2].to_owned(), "dataset");
        let url: String;
        let rights: String;
        let version: String;
        if let Some(record) = base.as_array().unwrap().iter().find(|v| v["path"] == p) {
            let field = |n: &str| record[n].as_str().unwrap().to_string();
            ensure!(
                record["sha256"] == hash && record["bytes"] == bytes,
                "failed pinned inventory {p}"
            );
            id = field("id");
            url = field("url");
            rights = field("license");
            version = field("version");
        } else if id == "thermophysical" || id == "15094979" {
            let meta = if id == "thermophysical" {
                id = parts[3].to_owned();
                format!("research/thermophysical/{id}.json")
            } else {
                format!("data/metadata/{id}.json")
            };
            let v: V = serde_json::from_reader(File::open(meta)?)?;
            let info = v["files"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["key"] == leaf)
                .unwrap();
            ensure!(info["size"] == bytes);
            version = id.clone();
            rights = v["metadata"]["license"]["id"].as_str().unwrap().to_string();
            url = info["links"]["self"].as_str().unwrap().into();
        } else if id == "nist" {
            rights = "NIST and third-party review".into();
            version = "2020-09-30".into();
            url = format!("https://data.nist.gov/od/ds/mds2-2422/{leaf}");
        } else if id == "solubench" {
            version = leaf.trim_end_matches(".zip").to_string();
            rights = "CC BY 4.0 benchmark, hold out".into();
            url = format!("https://codeload.github.com/levakrasnovs/SoluBench/zip/{version}");
        } else if id == "literature" && parts.len() == 5 {
            id = parts[3].to_string();
            version = id.clone();
            url = format!("https://pmc-oa-opendata.s3.amazonaws.com/{id}/{leaf}");
            label = "literature";
            rights = if leaf.contains("_si_") {
                "CC BY-NC 4.0 supplement, excluded"
            } else if leaf.contains("-s001") {
                "CC BY article, review supplement separately"
            } else {
                "CC BY 4.0 article, check third-party items"
            }
            .into();
        } else if leaf == "15142610.pdf" {
            id = "8123927".into();
            version = "15142610".into();
            url = "https://ndownloader.figshare.com/files/15142610".into();
            rights = "CC BY 4.0".into();
            label = "literature";
        } else if matches!(id.as_str(), "libraries" | "extra" | "literature")
            && (leaf.ends_with(".json") || leaf.ends_with("-list.xml"))
        {
            continue;
        } else {
            bail!("unclassified file {p}");
        }
        if leaf.ends_with("sha256") || leaf.ends_with("xsd") {
            label = "support";
        }
        let z = counts.entry(label.into()).or_default();
        z.0 += 1;
        z.1 += bytes;
        records.push(json!({"id":id,"role":label,"version":version,"url":url,"path":p,"bytes":bytes,"sha256":hash,"license":rights}));
    }
    let mut w = csv::Writer::from_writer(Vec::new());
    let header = [
        "id", "role", "version", "url", "path", "bytes", "sha256", "license",
    ];
    w.write_record(header)?;
    for v in &records {
        w.write_record(header.iter().map(|k| {
            if let Some(s) = v[k].as_str() {
                s.to_owned()
            } else {
                v[k].to_string()
            }
        }))?;
    }
    fs::write("DATASET_REGISTRY.csv", w.into_inner()?)?;
    fs::write(
        "data/manifests/acquisition_manifest.json",
        serde_json::to_string_pretty(&records)?,
    )?;
    File::create("data/manifests/raw.sha256")?.write_all(checks.as_bytes())?;
    println!(
        "{} files including reference metadata, {} catalogued payloads, {counts:?}",
        checks.lines().count(),
        records.len()
    );
    Ok(())
}
