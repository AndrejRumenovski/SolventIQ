mod decision;
mod few;
mod mix;
mod temperature;
use anyhow::{ensure, Result};
use nalgebra::{DMatrix, DVector};
use rayon::prelude::*;
use serde_json::{json, Value as V};
use sha2::{Digest, Sha256};
use solventiq_chemistry::{features, Features};
use solventiq_core::{Components, MIX, PURE};
use solventiq_ml::{inputs, median, DescriptorModel};
use solventiq_thermodynamics::{DeltaCpJPerMolK, Fusion, JoulePerMol, Kelvin};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs,
    time::Instant,
};
mod data;
mod graph;
mod metrics;
mod model;
use data::*;
use metrics::*;
const RAW: &str = "data/processed/phase_2";
const ROOT: &str = "benchmarks/phase_2";
fn hash(k: &str) -> u64 {
    u64::from_be_bytes(Sha256::digest(k.as_bytes())[..8].try_into().unwrap())
}
fn save(path: &str, obj: impl serde::Serialize) -> Result<()> {
    fs::write(path, serde_json::to_string_pretty(&obj)?)?;
    Ok(())
}
fn main() -> Result<()> {
    let start = Instant::now();
    let mode = std::env::args().nth(1).unwrap_or_default();
    ensure!(matches!(mode.as_str(), "prepare" | "dev" | "final"));
    let mut db = load(&mode)?;
    eprintln!("load {:.3}", start.elapsed().as_secs_f64());
    if mode == "prepare" {
        return Ok(());
    }
    db.check()?;
    let task = std::env::args().nth(2).unwrap_or_default();
    ensure!(
        matches!(
            task.as_str(),
            "temperature" | "decision" | "mix" | "graph" | "few" | "model"
        ),
        "unknown analysis"
    );
    if task == "decision" {
        decision::run(&db)?;
    }
    if task == "temperature" {
        temperature::run(&db)?;
    }
    if task == "mix" {
        mix::run(&db)?;
    }
    if task == "graph" {
        graph::run(&db)?;
    }
    if task == "model" {
        model::run(&db)?;
    }
    if task == "few" {
        few::run(&db)?;
    }
    Ok(())
}
