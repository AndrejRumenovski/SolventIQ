//! Historical training-corpus overlap audit, no imported labels for training.
use anyhow::Result;
use serde_json::json;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
fn main() -> Result<()> {
    let mut known = Map::new();
    for r in csv::Reader::from_path("research/identity/independent_reference.csv")?.records() {
        let r = r?;
        known.insert(
            r[0].to_string(),
            r[3].split('-').next().unwrap().to_string(),
        );
    }
    let mut docs = Set::new();
    let mut ids = Set::new();
    let mut syst = Set::new();
    let mut points = Set::new();
    let mut n = 0;
    let mut repeated = 0;
    let mut structures = Set::new();
    for r in csv::Reader::from_path("data/raw/phase_2/6984601/BigSolDB.csv")?.records() {
        let r = r?;
        n += 1;
        let s = r[0].to_string();
        let b = r[4].to_string();
        let pubid = r[5].trim().to_lowercase();
        if let Some(k) = known.get(&s) {
            structures.insert(k.clone());
        }
        docs.insert(pubid.clone());
        ids.insert(s.clone());
        syst.insert((s.clone(), b.clone()));
        if !points.insert((
            s,
            b,
            pubid,
            r[1].parse::<f64>()?.to_bits(),
            r[2].parse::<f64>()?.to_bits(),
        )) {
            repeated += 1;
        }
    }
    let mut overlap = 0;
    let mut shared = Set::new();
    let mut w = csv::Writer::from_path("data/processed/phase_2/legacy.csv")?;
    w.write_record([
        "row",
        "shared_doi",
        "shared_block_exact_smiles_map",
        "exact_point",
    ])?;
    for (i, r) in csv::Reader::from_path(solventiq_core::PURE)?
        .records()
        .enumerate()
    {
        let r = r?;
        let p = r[12].trim().to_lowercase();
        let exact = points.contains(&(
            r[0].to_string(),
            r[3].to_string(),
            p.clone(),
            r[1].parse::<f64>()?.to_bits(),
            r[4].parse::<f64>()?.to_bits(),
        ));
        if docs.contains(&p) {
            shared.insert(p.clone());
        }
        overlap += usize::from(exact);
        w.serialize((
            i + 1,
            docs.contains(&p),
            structures.contains(&known[&r[0]]),
            exact,
        ))?;
    }
    let obj = json!({"rows":n,"repeats":repeated,"systems":syst.len(),"solutes":ids.len(),"publications":docs.len(),"exact_v22_rows":overlap,"shared_publications":shared.len()});
    std::fs::write(
        "research/phase_2/legacy.json",
        serde_json::to_string_pretty(&obj)?,
    )?;
    println!("{obj}");
    Ok(())
}
