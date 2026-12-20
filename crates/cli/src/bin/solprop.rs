//! Inventory archive members in place. Never deserialize model checkpoints.
use anyhow::{ensure, Result};
use calamine::{Reader, Xlsx};
use solventiq_core::PURE;
use std::{
    collections::BTreeSet as Set,
    fs::File,
    io::{Cursor, Read},
};
fn doi(s: &str) -> String {
    let v = s.trim().to_lowercase();
    v.trim_start_matches("doi:")
        .trim()
        .trim_start_matches("https://doi.org/")
        .into()
}
fn main() -> Result<()> {
    let mut big = Set::new();
    for r in csv::Reader::from_path(PURE)?.records() {
        big.insert(doi(&r?[12]));
    }
    let mut a = zip::ZipArchive::new(File::open("data/raw/5970538/SolProp_v1.2.zip")?)?;
    let mut w = csv::Writer::from_path("research/datasets/solprop_inventory.csv")?;
    w.write_record([
        "member",
        "category",
        "rows_ex_header",
        "column_count",
        "solutes_raw",
        "solvents_raw",
        "normalized_doi",
        "doi_in_bigsol",
        "rows_shared_doi",
        "notes",
    ])?;
    let mut files = 0;
    for i in 0..a.len() {
        let mut f = a.by_index(i)?;
        let name = f.name().to_string();
        if name.ends_with(".pt") {
            files += 1;
        }
        if !name.contains("/Data/") || f.is_dir() {
            continue;
        }
        let class = if name.contains("QM.") {
            "calculated"
        } else if name.contains("SoluteDB") {
            "descriptor"
        } else {
            "curated"
        };
        if name.ends_with("xlsx") {
            let mut bytes = Vec::new();
            f.read_to_end(&mut bytes)?;
            let mut x: Xlsx<_> = Xlsx::new(Cursor::new(bytes))?;
            for sheet in x.sheet_names() {
                let r = x.worksheet_range(&sheet)?;
                let reference = sheet.to_lowercase().contains("reference");
                let skip = usize::from(sheet != "Abraham_references");
                let headers = r.rows().next().unwrap();
                let distinct = |col: &str| {
                    if let Some(j) = headers.iter().position(|v| v.to_string() == col) {
                        r.rows()
                            .skip(skip)
                            .map(|x| x[j].to_string())
                            .filter(|s| !s.is_empty())
                            .collect::<Set<_>>()
                            .len()
                            .to_string()
                    } else {
                        String::new()
                    }
                };
                let rows = r
                    .rows()
                    .skip(skip)
                    .filter(|r| r.iter().any(|v| !v.to_string().is_empty()))
                    .count();
                w.write_record([
                    format!("{name}/{sheet}").as_str(),
                    if reference { "bibliography" } else { class },
                    &rows.to_string(),
                    &r.width().to_string(),
                    &distinct(if class == "descriptor" {
                        "SMILES"
                    } else {
                        "smiles_solute"
                    }),
                    &distinct("smiles_solvent"),
                    "",
                    "",
                    "",
                    "Nonblank records excluding header if present. Check curation before use.",
                ])?;
                println!(
                    "{name} {sheet}: {:?}",
                    r.rows()
                        .next()
                        .map(|v| v.iter().take(8).collect::<Vec<_>>())
                );
            }
        } else {
            let mut reader = csv::Reader::from_reader(f);
            let header = reader.headers()?.clone();
            let col = |names: &[&str]| header.iter().position(|h| names.contains(&h));
            let (sol, solv, src) = (
                col(&["smiles solute", "solute_smiles"]),
                col(&["smiles solvent", "solvent_smiles"]),
                col(&["source"]),
            );
            ensure!(sol.is_some(), "missing solute");
            let (mut s, mut v, mut d) = (Set::new(), Set::new(), Set::new());
            let (mut count, mut shared) = (0, 0);
            let mut row = csv::StringRecord::new();
            while reader.read_record(&mut row)? {
                count += 1;
                let key = &row[sol.unwrap()];
                if !s.contains(key) {
                    s.insert(key.to_owned());
                }
                if let Some(j) = solv {
                    if !v.contains(&row[j]) {
                        v.insert(row[j].to_owned());
                    }
                }
                if let Some(j) = src {
                    let id = doi(&row[j]);
                    if id.starts_with("10.") {
                        shared += usize::from(big.contains(&id));
                        d.insert(id);
                    }
                }
            }
            w.write_record([&name,class,&count.to_string(),&header.len().to_string(),&s.len().to_string(),&v.len().to_string(),&d.len().to_string(),&d.intersection(&big).count().to_string(),&shared.to_string(),"Exact strings. Zero for absent fields. Shared article does not imply identical observations."])?;
        }
    }
    w.flush()?;
    println!(
        "{} archive entries, {} .pt files (unloaded)",
        a.len(),
        files
    );
    Ok(())
}
