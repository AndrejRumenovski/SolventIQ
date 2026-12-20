//! Dataset-wide representation audit and feature reproducibility check.
use anyhow::Result;
use solventiq_chemistry::{candidate, from_graph, graph};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
use std::path::Path;
#[derive(Default)]
struct Input {
    counts: [usize; 4],
    forms: Set<(String, String)>,
    cas: Set<String>,
    names: Set<String>,
    cid: Set<String>,
}
fn main() -> Result<()> {
    let mut inputs: Map<String, Input> = Map::new();
    let folder = Path::new("research/identity");
    for (path, cols) in [
        (
            "data/raw/22648301/BigSolDBv2.2.csv",
            vec![(0, 0, 8), (3, 1, 2)],
        ),
        (
            "data/raw/18660057/MixtureSolDB.csv",
            vec![(0, 2, 13), (8, 3, 6), (9, 3, 7)],
        ),
    ] {
        let mut r = csv::Reader::from_path(path)?;
        for &(j, _, _) in &cols {
            anyhow::ensure!(r.headers()?[j].starts_with("SMILES_"));
        }
        for record in r.records() {
            let row = record?;
            for &(j, role, name) in &cols {
                let a = inputs.entry(row[j].to_string()).or_default();
                a.counts[role] += 1;
                a.names.insert(row[name].to_string());
                if j == 0 {
                    if !row[name + 1].is_empty() {
                        a.cas.insert(row[name + 1].to_string());
                    }
                    if !row[name + 2].is_empty() {
                        a.cid.insert(row[name + 2].to_string());
                    }
                    if role == 0 && !row[13].is_empty() {
                        a.forms.insert((row[12].to_string(), row[13].to_string()));
                    }
                }
            }
        }
    }
    let mut writer = csv::Writer::from_path(folder.join("molecule_validation_results.csv"))?;
    writer.write_record([
        "input",
        "pure_solute_rows",
        "pure_solvent_rows",
        "mix_solute_rows",
        "mix_solvent_occurrences",
        "names",
        "cas",
        "cid",
        "doi_form_labels",
        "status",
        "candidate",
        "bonds",
        "mw",
        "heavy",
        "hbd",
        "hba",
        "tpsa",
        "logp",
        "rotors",
        "charge",
        "ecfp4_bits",
        "roundtrip_fp",
    ])?;
    let mut status: Map<String, usize> = Map::new();
    for (s, a) in inputs {
        let mut line = vec![s.clone()];
        line.extend(a.counts.map(|x| x.to_string()));
        line.extend(
            [a.names.len(), a.cas.len(), a.cid.len(), a.forms.len()].map(|x| x.to_string()),
        );
        let result = graph(&s).and_then(|m| Ok((from_graph(&m)?, m.bond_count())));
        let n = line.len();
        match result {
            Err(e) => {
                line.push(format!("rejected: {e}"));
                line.resize(22, String::new());
            }
            Ok((feat, bonds)) => {
                let candidate = candidate(&s);
                let (label, canonical) = match candidate {
                    Ok(x) => ("ok".to_string(), x),
                    Err(e) => (format!("candidate unavailable: {e}"), String::new()),
                };
                let invariant = solventiq_chemistry::features(&canonical)
                    .is_ok_and(|features| features.fingerprint == feat.fingerprint);
                line.extend([label, canonical, bonds.to_string()]);
                line.extend(feat.descriptors.map(|d| d.to_string()));
                line.push(
                    feat.fingerprint
                        .iter()
                        .map(|w| w.count_ones())
                        .sum::<u32>()
                        .to_string(),
                );
                line.push(invariant.to_string());
            }
        }
        *status.entry(line[n].clone()).or_default() += 1;
        writer.write_record(line)?;
    }
    writer.flush()?;
    println!("{status:?}");
    Ok(())
}
