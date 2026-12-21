mod cosmo;
mod eval;
mod intake;
mod menu;
mod mix;
mod net;
mod physical_check;
use anyhow::{ensure, Result};
use sha2::{Digest, Sha256};
use solventiq_chemistry::{features, Features};
use solventiq_core::{Components, MIX, PURE};
use solventiq_thermodynamics::{DeltaCpJPerMolK, Fusion, JoulePerMol, Kelvin};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs,
};
#[allow(dead_code)]
#[path = "../../phase_2/src/data.rs"]
mod data;
use data::*;
const ROOT: &str = "benchmarks/phase_2";
const RAW: &str = "data/processed/phase_2";
const OUT: &str = "benchmarks/phase_4e";
const TRACE: &str = "data/processed/phase_4e";
fn avg(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}
fn final_preds(model: &str) -> Result<Map<usize, f64>> {
    let mut x = Map::new();
    for r in csv::Reader::from_path(format!("{RAW}/final/blind.csv"))?.records() {
        let r = r?;
        if &r[0] == model {
            ensure!(x.insert(r[1].parse()?, r[5].parse()?).is_none())
        }
    }
    Ok(x)
}
fn family(s: &str) -> &'static str {
    if s.contains('.') {
        "multifragment"
    } else if s.contains('+') || s.contains("-]") {
        "charged sites"
    } else if s.contains("S(=O)") {
        "oxidized S proxy"
    } else if s.contains("C(=O)O") || s.contains("OC(=O)") {
        "acid or ester proxy"
    } else if s.contains('n') {
        "aromatic N"
    } else if s.contains('N') {
        "other N"
    } else if s.contains('O') {
        "other O"
    } else {
        "remaining"
    }
}
fn bin(x: f64, edges: &[f64]) -> String {
    let i = edges.partition_point(|&a| x >= a);
    format!(
        "{}..{}",
        if i == 0 {
            "min".into()
        } else {
            edges[i - 1].to_string()
        },
        if i == edges.len() {
            "max".into()
        } else {
            edges[i].to_string()
        }
    )
}
fn residual(d: &Data) -> Result<()> {
    let p = final_preds("extended")?;
    let mut v = Map::<(&str, String), Vec<(usize, f64)>>::new();
    let mut blocks = Map::<(usize, u64), Vec<f64>>::new();
    let train = d
        .pure
        .iter()
        .filter(|r| r.fold >= 2)
        .map(|r| r.s)
        .collect::<Set<_>>();
    let sc = train
        .iter()
        .map(|&i| &d.mol[i].scaffold)
        .collect::<Set<_>>();
    let solvents = d
        .pure
        .iter()
        .filter(|r| r.fold >= 2)
        .map(|r| r.b)
        .collect::<Set<_>>();
    let mut sim = Map::new();
    let mut total = 0.;
    let mut sq = 0.;
    let mut n = 0;
    for r in d.pure.iter().filter(|r| r.fold == 0) {
        let e = p[&r.n] - r.y;
        total += e.abs();
        sq += e * e;
        n += 1;
        blocks.entry((r.panel, r.t.to_bits())).or_default().push(e);
        let a = d.feat(r.s);
        let x = a.descriptors;
        let s = &d.mol[r.s];
        let f = *sim.entry(r.s).or_insert_with(|| {
            train
                .iter()
                .map(|&i| a.tanimoto(d.feat(i)))
                .fold(0., f64::max)
        });
        for (dim, k) in [
            ("all", "eligible".into()),
            ("motif", family(&s.raw).into()),
            ("scaffold", s.scaffold.clone()),
            ("solute", s.key.clone()),
            ("solvent", d.mol[r.b].raw.clone()),
            ("new_solvent", (!solvents.contains(&r.b)).to_string()),
            ("new_scaffold", (!sc.contains(&s.scaffold)).to_string()),
            ("similarity", bin(f, &[0.25, 0.4, 0.6, 0.8])),
            ("MW", bin(x[0], &[150., 300., 500.])),
            ("TPSA", bin(x[4], &[40., 80., 120.])),
            ("logP", bin(x[5], &[0., 2., 4.])),
            ("donor", bin(x[2], &[1., 3.])),
            ("acceptor", bin(x[3], &[2., 5.])),
            ("T", bin(r.t, &[280., 300., 330.])),
            ("y", bin(r.y, &[-5., -4., -3., -2., -1.])),
            ("Tm", bin(r.thermal[0], &[1., 350., 450.])),
            ("H_kJ", bin(r.thermal[1], &[0.01, 20., 40.])),
            ("higher", r.quality.to_string()),
            ("DSC", r.ideal.is_some().to_string()),
            ("label", r.label.to_string()),
            ("transition", r.transition.to_string()),
            ("article", r.doc.to_string()),
            ("component", r.group.to_string()),
            ("lab", "unknown".into()),
        ] {
            v.entry((dim, k)).or_default().push((r.group, e));
        }
    }
    ensure!(n == 24129);
    let mut w = csv::Writer::from_path(format!("{OUT}/residuals.csv"))?;
    w.write_record([
        "dimension",
        "level",
        "rows",
        "components",
        "mae",
        "bias",
        "rmse",
        "abs_share",
    ])?;
    for ((dim, k), a) in v {
        let m = a.len() as f64;
        let sum = a.iter().map(|p| p.1.abs()).sum::<f64>();
        w.serialize((
            dim,
            k,
            m as usize,
            a.iter().map(|p| p.0).collect::<Set<_>>().len(),
            sum / m,
            a.iter().map(|p| p.1).sum::<f64>() / m,
            (a.iter().map(|p| p.1 * p.1).sum::<f64>() / m).sqrt(),
            sum / total,
        ))?;
    }
    println!("blind {n} {} {}", total / n as f64, (sq / n as f64).sqrt());
    for min in [1, 3, 6] {
        let mut ss = 0.;
        let mut within = 0.;
        let mut count = 0;
        let mut panels = 0;
        for a in blocks.values().filter(|v| v.len() >= min) {
            panels += 1;
            count += a.len();
            let m = avg(a);
            for &e in a {
                ss += e * e;
                within += (e - m).powi(2)
            }
        }
        println!(
            "minimum {min}: {count} rows {panels} panels shared SSE fraction {} within RMS {}",
            1. - within / ss,
            (within / count as f64).sqrt()
        );
    }
    Ok(())
}
fn main() -> Result<()> {
    let stage = std::env::args().nth(1).unwrap_or_default();
    let d = load("dev")?;
    match stage.as_str() {
        "intake" => intake::ingest(&d),
        "physical-check" => physical_check::run(d),
        "cosmo" => cosmo::run(&d),
        "equilibrium" => cosmo::solve(d),
        "dev" | "final" => net::run(&d, stage == "dev"),
        "evaluate" => eval::run(&d),
        "mix" => mix::run(),
        "menu" => menu::run(),
        "residual" => residual(&d),
        _ => anyhow::bail!("unknown stage"),
    }
}
