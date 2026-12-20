//! P3. Re-read original article JSON members without expanding the archive.
use anyhow::{ensure, Result};
use flate2::read::GzDecoder;
use serde_json::Value as V;
use solventiq_core::{MIX, PURE};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs::File,
    io::BufReader,
};
fn array(x: &V) -> &[V] {
    x.as_array().map_or(&[], Vec::as_slice)
}
struct Case {
    doi: String,
    solute: String,
    solvent: String,
    curve: Vec<(f64, f64)>,
}
fn extract(b: &V, doi: &str, keys: &Map<u64, String>) -> Option<Case> {
    let (phase, props, vars, comp) = (
        array(&b["PhaseID"]),
        array(&b["Property"]),
        array(&b["Variable"]),
        array(&b["Component"]),
    );
    if phase.len() != 2
        || !phase.iter().any(|p| p["ePhase"] == "Liquid")
        || comp.len() != 2
        || props.len() != 1
        || vars.len() != 1
    {
        return None;
    }
    let num = phase.iter().find(|p| p["ePhase"] == "Crystal")?["RegNum"]["nOrgNum"].as_u64()?;
    let i = comp.iter().position(|p| p["RegNum"]["nOrgNum"] == num)?;
    let solute = keys.get(&num)?;
    let solvent = keys.get(&comp[1 - i]["RegNum"]["nOrgNum"].as_u64()?)?;
    if solute == solvent {
        return None;
    }
    let p = &props[0];
    let field = &p["Property-MethodID"];
    if field["PropertyGroup"]["CompositionAtPhaseEquilibrium"]["ePropName"] != "Mole fraction"
        || field["RegNum"]["nOrgNum"] != num
        || p["PropPhaseID"]["ePropPhase"] != "Liquid"
        || p["ePresentation"] != "Direct value, X"
        || vars[0]["VariableID"]["VariableType"]["eTemperature"] != "Temperature, K"
    {
        return None;
    }
    let mut series = vec![];
    for row in array(&b["NumValues"]) {
        let v = array(&row["VariableValue"])
            .iter()
            .find(|v| v["nVarNumber"] == vars[0]["nVarNumber"])?;
        let prop = array(&row["PropertyValue"])
            .iter()
            .find(|v| v["nPropNumber"] == p["nPropNumber"])?;
        let (t, x) = (v["nVarValue"].as_f64()?, prop["nPropValue"].as_f64()?);
        if t > 0. && x > 0. && x < 1. {
            series.push((t, x));
        }
    }
    series.sort_by(|a, b| a.0.total_cmp(&b.0));
    series.dedup();
    if series.len() < 5 || series.windows(2).any(|w| w[0].0 == w[1].0) {
        return None;
    }
    let (c, h) = (series[0], *series.last()?);
    if h.0 - c.0 < 20. {
        return None;
    }
    let dist = |x: f64| (x - (c.0 + h.0) / 2.).abs();
    let m = *series
        .iter()
        .min_by(|a, b| dist(a.0).total_cmp(&dist(b.0)))?;
    if m.0 - c.0 < 5. || h.0 - m.0 < 5. {
        return None;
    }
    Some(Case {
        doi: doi.to_owned(),
        solute: solute.clone(),
        solvent: solvent.clone(),
        curve: series,
    })
}
fn main() -> Result<()> {
    let mut seen = Set::new();
    let mut solutes = Set::new();
    let mut inchis = Set::new();
    for (path, col) in [(PURE, 12), (MIX, 17)] {
        for row in csv::Reader::from_path(path)?.records() {
            let r = row?;
            seen.insert(r[col].trim().to_lowercase());
            solutes.insert(r[0].to_string());
        }
    }
    for row in csv::Reader::from_path("research/identity/independent_reference.csv")?.records() {
        let r = row?;
        if solutes.contains(&r[0]) && !r[3].is_empty() {
            inchis.insert(r[3].to_string());
        }
    }
    ensure!(!inchis.is_empty());
    let mut ar = tar::Archive::new(GzDecoder::new(BufReader::new(File::open(
        "data/raw/nist/ThermoML.v2020-09-30.tgz",
    )?)));
    let mut cases = vec![];
    for item in ar.entries()? {
        let file = item?;
        let name = file.path()?.to_string_lossy().to_string();
        let Some(doi) = name.strip_suffix(".json") else {
            continue;
        };
        if seen.contains(&doi.to_lowercase()) {
            continue;
        }
        let article: V = serde_json::from_reader(file)?;
        let doi = article["Citation"]["sDOI"]
            .as_str()
            .unwrap_or(doi)
            .trim()
            .to_lowercase();
        if seen.contains(&doi) {
            continue;
        }
        let keys = array(&article["Compound"])
            .iter()
            .filter_map(|c| {
                Some((
                    c["RegNum"]["nOrgNum"].as_u64()?,
                    c["sStandardInChIKey"].as_str()?.to_owned(),
                ))
            })
            .filter(|(_, k)| !k.is_empty())
            .collect::<Map<_, _>>();
        cases.extend(
            array(&article["PureOrMixtureData"])
                .iter()
                .filter_map(|b| extract(b, &doi, &keys)),
        );
    }
    let mut out = csv::Writer::from_path("data/processed/phase_2/external.csv")?;
    out.write_record(["id", "doi", "solute", "solvent", "T", "x", "unseen"])?;
    for (i, c) in cases.iter().enumerate() {
        for (t, x) in &c.curve {
            out.serialize((
                i,
                &c.doi,
                &c.solute,
                &c.solvent,
                t,
                x,
                !inchis.contains(&c.solute),
            ))?;
        }
    }
    println!("{} external blocks", cases.len());
    Ok(())
}
