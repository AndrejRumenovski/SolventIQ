//! P3. Re-read original article JSON members without expanding the archive.
use anyhow::{ensure, Result};
use flate2::read::GzDecoder;
use serde_json::{json, Value as V};
use solventiq_cli::predict;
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
    err: f64,
    control: f64,
    direct: f64,
    valid: bool,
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
    let y = predict(c.0, m, h).ok()?;
    Some(Case {
        doi: doi.to_owned(),
        solute: solute.clone(),
        solvent: solvent.clone(),
        err: (y - c.1.log10()).abs(),
        control: (m.1.log10() - c.1.log10()).abs(),
        direct: (m.1.log10() + (h.1.log10() - m.1.log10()) * (c.0 - m.0) / (h.0 - m.0)
            - c.1.log10())
        .abs(),
        valid: y < 0.,
    })
}
fn summary(v: &[&Case], radius: f64) -> V {
    if v.is_empty() {
        return json!({"series":0});
    }
    let mut articles = Map::<&str, f64>::new();
    let mut systems = Set::new();
    let mut solutes = Set::new();
    let mut errors = vec![];
    for c in v {
        let e = articles.entry(&c.doi).or_default();
        *e = e.max(c.err);
        solutes.insert(&c.solute);
        systems.insert((&c.solute, &c.solvent));
        errors.push(c.err);
    }
    errors.sort_by(f64::total_cmp);
    let n = v.len();
    json!({"series":n,"articles":articles.len(),"solutes":solutes.len(),"systems":systems.len(),"invalid":v.iter().filter(|s|!s.valid).count(),"mae_logx":errors.iter().sum::<f64>()/n as f64,"median_abs_logx":(errors[n/2]+errors[(n-1)/2])/2.,"rmse_logx":(errors.iter().map(|x|x*x).sum::<f64>()/n as f64).sqrt(),"worst_abs_logx":errors.last(),"posthoc_direct_mae":v.iter().map(|s|s.direct).sum::<f64>()/n as f64,"control_mae":v.iter().map(|s|s.control).sum::<f64>()/n as f64,"row_coverage":v.iter().filter(|s|s.err<=radius).count() as f64/n as f64,"article_coverage":articles.values().filter(|&&x|x<=radius).count() as f64/articles.len() as f64})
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
    let radius = serde_json::from_reader::<_, V>(File::open(
        "experiments/transfer/identified/results.json",
    )?)?["two_point"]["radius_90"]
        .as_f64()
        .unwrap();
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
    let summary = json!({"reference_solutes":solutes.len(),"reference_inchikeys":inchis.len(),"radius":radius,"novel_paper":summary(&cases.iter().collect::<Vec<_>>(),radius),"novel_paper_and_solute":summary(&cases.iter().filter(|s|!inchis.contains(&s.solute)).collect::<Vec<_>>(),radius)});
    std::fs::write(
        "experiments/transfer/external.json",
        serde_json::to_string_pretty(&summary)?,
    )?;
    println!("{summary:#}");
    Ok(())
}
