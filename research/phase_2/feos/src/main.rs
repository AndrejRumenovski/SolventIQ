use feos::pcsaft::{PcSaft, PcSaftParameters};
use feos_core::{parameter::IdentifierOption, DensityInitialization, State};
use nalgebra::dvector;
use quantity::{BAR, KELVIN, MOL};
use serde_json::{json, Value};
use solventiq_thermodynamics::*;
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    sync::Arc,
};
type Res<T> = Result<T, Box<dyn std::error::Error>>;
const PURE: &str = "tmp/phase2/source/feos/parameters/pcsaft/esper2023.json";
const BINARY: &str = "tmp/phase2/source/feos/parameters/pcsaft/rehner2023_binary.json";
fn fluid(a: &str, b: &str, pair: bool) -> Res<Arc<PcSaft>> {
    Ok(Arc::new(PcSaft::new(PcSaftParameters::from_json(
        vec![a, b],
        PURE,
        pair.then_some(BINARY),
        IdentifierOption::Cas,
    )?)))
}
fn gamma(f: &Arc<PcSaft>, t: f64, x: f64) -> Res<[f64; 2]> {
    let s = State::new_npt(
        f,
        t * KELVIN,
        BAR,
        &dvector![x, 1. - x] * MOL,
        Some(DensityInitialization::Liquid),
    )?;
    let g = s.ln_symmetric_activity_coefficient()?;
    Ok([g[0], g[1]])
}
fn root(f: &Arc<PcSaft>, t: f64, ideal: f64) -> Option<f64> {
    let h =
        |p: f64| Some(p + gamma(f, t, 10f64.powf(p)).ok()?[0] / std::f64::consts::LN_10 - ideal);
    let (mut a, mut b) = (-14., -1e-6);
    if !(h(a)? < 0. && h(b)? > 0.) {
        return None;
    }
    for _ in 0..50 {
        let c = (a + b) * 0.5;
        let d = h(c)?;
        if d.abs() < 1e-9 {
            return Some(c);
        }
        if d < 0. {
            a = c
        } else {
            b = c
        }
    }
    None
}
fn read(path: &str) -> Res<Vec<csv::StringRecord>> {
    Ok(csv::Reader::from_path(path)?
        .records()
        .collect::<csv::Result<_>>()?)
}
fn main() -> Res<()> {
    let params = |p| -> Res<Vec<Value>> { Ok(serde_json::from_slice(&std::fs::read(p)?)?) };
    let mut pure = Map::new();
    let mut dup = Set::new();
    for k in params(PURE)? {
        let a = &k["identifier"];
        if let (Some(i), Some(c)) = (a["inchi"].as_str(), a["cas"].as_str()) {
            if !i.is_empty() && pure.insert(i.to_string(), c.to_string()).is_some() {
                dup.insert(i.to_string());
            }
        }
    }
    pure.retain(|i, _| !dup.contains(i));
    let mut bin = Set::new();
    for k in params(BINARY)? {
        let a = k["id1"]["cas"].as_str().unwrap();
        let b = k["id2"]["cas"].as_str().unwrap();
        bin.insert((a.to_string(), b.to_string()));
        bin.insert((b.to_string(), a.to_string()));
    }
    let mut cas = Map::new();
    for r in read("research/identity/independent_reference.csv")? {
        if let Some(c) = pure.get(&r[2]) {
            cas.insert(r[0].to_owned(), c.clone());
        }
    }
    let records = read("data/raw/22648301/BigSolDBv2.2.csv")?;
    let mut dsc = Map::<_, Map<_, f64>>::new();
    for r in read("data/processed/phase_2/dev/thermal.csv")? {
        if &r[3] == "false" {
            dsc.entry(r[1].parse::<usize>()?)
                .or_default()
                .insert(r[0].to_owned(), r[5].parse()?);
        }
    }
    let mut sets = Map::<_, Vec<_>>::new();
    for &id in dsc.keys() {
        let r = &records[id - 1];
        if let (Some(a), Some(b)) = (cas.get(&r[0]), cas.get(&r[3])) {
            sets.entry((a.clone(), b.clone())).or_default().push(id);
        }
    }
    let mut w = csv::Writer::from_path("benchmarks/phase_2/feos.csv")?;
    w.write_record([
        "id",
        "solute_cas",
        "solvent_cas",
        "T",
        "k_available",
        "y",
        "ideal",
        "direct",
        "residual",
        "zero_k",
        "published_k",
    ])?;
    for ((a, b), ids) in &sets {
        let pair = bin.contains(&(a.clone(), b.clone()));
        let f = fluid(a, b, false)?;
        let g = if pair { Some(fluid(a, b, true)?) } else { None };
        for &id in ids {
            let r = &records[id - 1];
            let t = r[1].parse()?;
            let p = &dsc[&id];
            let x = p["ideal"];
            w.serialize((
                id,
                a,
                b,
                t,
                pair,
                r[4].parse::<f64>()?.log10(),
                x,
                p["structure"],
                p["residual"],
                root(&f, t, x),
                g.as_ref().and_then(|k| root(k, t, x)),
            ))?;
        }
    }
    let x = 0.252;
    let t = 343.15;
    let n = Nrtl {
        b12_k: -121.2691 * 4.184 / R,
        b21_k: 1337.8574 * 4.184 / R,
        alpha: 0.2974,
    };
    let nr = n.ln_gamma(Kelvin::new(t)?, MoleFraction::new(x)?)?.exp();
    let calc = |k| -> Res<_> { Ok(gamma(&fluid("64-17-5", "7732-18-5", k)?, t, x)?.map(f64::exp)) };
    let out = json!({"pure_unique":pure.len(),"mapped":cas.len(),"binary_bidirectional":bin.len(),"dev_dsc":dsc.len(),"dev_systems":sets.len(),"dev_rows":sets.values().map(Vec::len).sum::<usize>(),"ethanol_water":{"nrtl_gamma1":nr,"zero":calc(false)?,"available":bin.contains(&("64-17-5".into(),"7732-18-5".into())),"file":calc(true)?}});
    std::fs::write(
        "benchmarks/phase_2/feos.json",
        serde_json::to_vec_pretty(&out)?,
    )?;
    println!("{out}");
    Ok(())
}
