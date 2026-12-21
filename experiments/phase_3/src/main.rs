use anyhow::{ensure, Result};
use serde_json::{json, Value as V};
use sha2::{Digest, Sha256};
use solventiq_chemistry::{features, Features};
use solventiq_core::{Components, MIX, PURE};
use solventiq_thermodynamics::{DeltaCpJPerMolK, Fusion, JoulePerMol, Kelvin};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs,
    time::Instant,
};
#[allow(dead_code)]
#[path = "../../phase_2/src/data.rs"]
mod data;
use data::*;
mod decision;
mod diagnostics;
mod forest;
mod mix;
mod rank;
mod source;
const ROOT: &str = "benchmarks/phase_2";
const RAW: &str = "data/processed/phase_2";
const OUT: &str = "benchmarks/phase_3";
const TRACE: &str = "data/processed/phase_3";
fn save(name: &str, data: impl serde::Serialize) -> Result<()> {
    fs::write(
        format!("{OUT}/{name}.json"),
        serde_json::to_string_pretty(&data)?,
    )?;
    Ok(())
}
fn mean(a: &[f64]) -> f64 {
    a.iter().sum::<f64>() / a.len() as f64
}
fn ratio(a: f64, b: f64) -> f64 {
    a / b
}
fn paired(v: &[(usize, f64)]) -> V {
    let mut g = Map::<_, Vec<_>>::new();
    for &(k, x) in v {
        g.entry(k).or_default().push(x);
    }
    let a = g.values().map(|x| mean(x)).collect::<Vec<_>>();
    bootstrap(&a.iter().map(|&x| (x, 1.)).collect::<Vec<_>>())
}
fn bootstrap(a: &[(f64, f64)]) -> V {
    let mut seed = 7391u64;
    let mut samples = Vec::new();
    for _ in 0..2000 {
        let (mut x, mut n) = (0., 0.);
        for _ in a {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let p = a[((seed as u128 * a.len() as u128) >> 64) as usize];
            x += p.0;
            n += p.1;
        }
        if n > 0. {
            samples.push(x / n)
        }
    }
    if samples.is_empty() {
        return V::Null;
    }
    samples.sort_by(f64::total_cmp);
    let m = a.iter().map(|x| x.0).sum::<f64>() / a.iter().map(|x| x.1).sum::<f64>();
    let sd =
        (a.iter().map(|x| (x.0 - m * x.1).powi(2)).sum::<f64>() / (a.len() as f64 - 1.)).sqrt();
    json!({"groups":a.len(),"estimate":m,"ci":[samples[samples.len()/40],samples[39*samples.len()/40]],"sd_numerator_residual":sd})
}
#[derive(Clone, Copy)]
struct Error {
    g: usize,
    cal: bool,
    e: f64,
    scale: f64,
}
fn bands(v: &[Error]) -> V {
    calibrated(v, 2.)
}
fn calibrated(v: &[Error], width: f64) -> V {
    let mut max = Map::<_, f64>::new();
    for p in v.iter().filter(|r| r.cal) {
        let x = max.entry(p.g).or_default();
        *x = x.max(p.e / p.scale)
    }
    let Ok(q) = solventiq_uncertainty::upper(&max.values().copied().collect::<Vec<_>>(), 0.9)
    else {
        return V::Null;
    };
    let mut groups = Map::<usize, (usize, usize)>::new();
    let (mut w, mut yes, mut no) = (vec![], vec![], vec![]);
    for p in v.iter().filter(|r| !r.cal) {
        let x = groups.entry(p.g).or_default();
        x.0 += usize::from(p.e <= q * p.scale);
        x.1 += 1;
        w.push(2. * q * p.scale);
        if 2. * q * p.scale <= width {
            yes.push(p.e)
        } else {
            no.push(p.e)
        }
    }
    w.sort_by(f64::total_cmp);
    let n = w.len();
    if n == 0 {
        return V::Null;
    }
    json!({"q":q,"cal_groups":max.len(),"width":mean(&w),"median":(w[n/2]+w[(n-1)/2])/2.,"group_coverage":groups.values().filter(|x|x.0==x.1).count() as f64/groups.len() as f64,"worst":groups.values().map(|x|x.0 as f64/x.1 as f64).fold(1.,f64::min),"abstention":no.len() as f64/n as f64,"accepted_mae":mean(&yes),"rejected_mae":mean(&no)})
}
fn main() -> Result<()> {
    fs::create_dir_all(TRACE)?;
    let task = std::env::args().nth(1).unwrap_or_default();
    match task.as_str() {
        "source" => source::run(),
        "decision" => decision::run(),
        "diagnostics" => diagnostics::run(),
        "mix" => mix::run(),
        "rank" => rank::run(&load("final")?),
        "forest" => {
            let t = Instant::now();
            let d = load("final")?;
            eprintln!("load_and_features {}", t.elapsed().as_secs_f64());
            forest::run(&d)
        }
        _ => anyhow::bail!("unknown task"),
    }
}
