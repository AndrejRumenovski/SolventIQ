//! Flag overlap by source DOI. No observations are exported as independent training data.
use anyhow::{ensure, Context, Result};
use calamine::{open_workbook, Reader, Xlsx};
use flate2::read::GzDecoder;
use serde_json::{json, Value as V};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs::{self, File},
    io::{BufRead, BufReader},
};
const OUT: &str = "research/thermophysical";
type Key = (String, String, u64);

fn main() -> Result<()> {
    let nist = fs::read_to_string("data/processed/thermophysical/doi.txt")?
        .lines()
        .map(String::from)
        .collect::<Set<_>>();
    let mut coverage = Map::new();
    let mut big_keys = Set::new();
    let mut big_smiles = Set::new();
    let mut all_seen = Set::new();
    for (name, path) in [
        ("BigSolDB", "data/raw/22648301/BigSolDBv2.2.csv"),
        ("MixtureSolDB", "data/raw/18660057/MixtureSolDB.csv"),
    ] {
        let mut r = csv::Reader::from_path(path)?;
        let source = r
            .headers()?
            .iter()
            .position(|s| s == "Source")
            .context("no Source")?;
        let mut papers = Set::new();
        let mut rows = 0;
        let mut overlap = 0;
        for rec in r.records() {
            let rec = rec?;
            let doi = rec[source].trim().to_lowercase();
            rows += 1;
            if nist.contains(&doi) {
                overlap += 1;
            }
            all_seen.insert(doi.clone());
            papers.insert(doi);
            if name == "BigSolDB" {
                big_keys.insert((
                    rec[0].to_owned(),
                    rec[3].to_owned(),
                    rec[1].parse::<f64>()?.to_bits(),
                ));
                big_smiles.insert(rec[0].to_owned());
            }
        }
        coverage.insert(name,json!({"rows":rows,"distinct_sources":papers.len(),"shared_dois_with_nist":papers.intersection(&nist).count(),"rows_with_nist_doi":overlap}));
    }
    let mut candidate = 0;
    let mut systems = Set::new();
    let mut articles = Set::new();
    let mut unseen = 0;
    let mut unseen_systems = Set::new();
    let mut unseen_dois = Set::new();
    let lines = BufReader::new(GzDecoder::new(File::open(
        "data/processed/thermophysical/blocks.jsonl.gz",
    )?));
    for line in lines.lines() {
        let line = line?;
        if !line.contains("\"candidate\":\"SLE\"") {
            continue;
        }
        let v: V = serde_json::from_str(&line)?;
        let Some(keys) = v["standard_inchikeys"].as_array() else {
            continue;
        };
        if keys.len() != 2
            || keys[0] == keys[1]
            || v["phases"].as_array().context("phases")?.len() != 2
        {
            continue;
        }
        let Some(regnum) = v["phases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["ePhase"] == "Crystal")
            .and_then(|p| p["RegNum"]["nOrgNum"].as_u64())
        else {
            continue;
        };
        let Some(i) = v["components"]
            .as_array()
            .unwrap()
            .iter()
            .position(|p| p["RegNum"]["nOrgNum"] == regnum)
        else {
            continue;
        };
        let temp =
            v["variables"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["VariableID"]["VariableType"]["eTemperature"] == "Temperature, K")
                || v["constraints"].as_array().unwrap().iter().any(|p| {
                    p["ConstraintID"]["ConstraintType"]["eTemperature"] == "Temperature, K"
                });
        if !temp {
            continue;
        }
        for p in v["properties"].as_array().unwrap() {
            let field = &p["Property-MethodID"];
            if field["PropertyGroup"]["CompositionAtPhaseEquilibrium"]["ePropName"]
                != "Mole fraction"
                || field["RegNum"]["nOrgNum"] != regnum
                || p["PropPhaseID"]["ePropPhase"] != "Liquid"
                || p["ePresentation"] != "Direct value, X"
            {
                continue;
            }
            let n = v["inside_unit_interval"][p["nPropNumber"].to_string()]
                .as_u64()
                .unwrap_or(0);
            if n == 0 {
                continue;
            }
            let doi = v["doi"].as_str().unwrap().to_lowercase();
            let system = (keys[i].to_string(), keys[1 - i].to_string());
            candidate += n;
            articles.insert(doi.clone());
            systems.insert(system.clone());
            if !all_seen.contains(&doi) {
                unseen += n;
                unseen_dois.insert(doi);
                unseen_systems.insert(system);
            }
        }
    }
    coverage.insert("NIST_filtered_binary_sle",json!({"values":candidate,"systems":systems.len(),"dois":articles.len(),"values_outside_both_doi_lists":unseen,"systems_outside_both_doi_lists":unseen_systems.len(),"dois_outside_both_lists":unseen_dois.len()}));
    let mut aux = csv::Writer::from_path(format!("{OUT}/fusion_cycle_inventory.csv"))?;
    aux.write_record([
        "member",
        "rows",
        "target",
        "finite_target",
        "matching_BigSolDB_solute_rows",
        "matching_BigSolDB_system_T_rows",
        "matching_BigSolDB_distinct_system_T",
        "zero_x_rows",
    ])?;
    let mut input = zip::ZipArchive::new(File::open(
        "data/raw/thermophysical/16275416/Fusion_Cycle.zip",
    )?)?;
    let mut datasets = Map::new();
    for i in 0..input.len() {
        let member = input.by_index(i)?;
        let name = member.name().to_owned();
        if !name.ends_with(".csv") || name.starts_with("__MACOSX/") {
            continue;
        }
        let mut r = csv::Reader::from_reader(member);
        let headers = r.headers()?.clone();
        let col = |name: &str| headers.iter().position(|v| v == name);
        let target = [
            "dHfus [kcal/mol]",
            "Tm[K]",
            "lngamma_cosmo",
            "lngamma",
            "mole_fraction",
            "logP",
        ]
        .into_iter()
        .find_map(col)
        .context("unsupported target")?;
        let smiles = [
            "solute_smiles_canonical",
            "solute_smiles",
            "SMILES",
            "smiles",
        ]
        .into_iter()
        .find_map(col)
        .context("missing structure")?;
        let solvent = col("solvent_smiles_canonical").or_else(|| col("solvent_smiles"));
        let temp = col("Temperature [K]");
        let fraction = col("x []").or_else(|| col("x"));
        let mut rows = 0;
        let mut valid = 0;
        let mut match_s = 0;
        let mut match_t = 0;
        let mut zero_x = 0;
        let mut matched = Set::<Key>::new();
        for rec in r.records() {
            let rec = rec?;
            rows += 1;
            if let Some(ds) = col("Dataset") {
                *datasets.entry(rec[ds].to_owned()).or_insert(0usize) += 1;
            }
            if rec[target].parse::<f64>().is_ok_and(f64::is_finite) {
                valid += 1;
            }
            if fraction.is_some_and(|i| rec[i].parse::<f64>().is_ok_and(|x| x == 0.)) {
                zero_x += 1;
            }
            if big_smiles.contains(&rec[smiles]) {
                match_s += 1;
                if let (Some(solvent), Some(temp)) = (solvent, temp) {
                    if let Ok(t) = rec[temp].parse::<f64>() {
                        let k = (rec[smiles].to_owned(), rec[solvent].to_owned(), t.to_bits());
                        if big_keys.contains(&k) {
                            match_t += 1;
                            matched.insert(k);
                        }
                    }
                }
            }
        }
        let optional = |v: usize| (solvent.is_some() && temp.is_some()).then_some(v);
        aux.serialize((
            &name,
            rows,
            &headers[target],
            valid,
            match_s,
            optional(match_t),
            optional(matched.len()),
            fraction.map(|_| zero_x),
        ))?;
    }
    aux.flush()?;
    coverage.insert(
        "Fusion_Cycle_all_solubility_dataset_labels",
        json!(datasets),
    );
    let mut des = csv::Writer::from_path(format!("{OUT}/des_inventory.csv"))?;
    des.write_record([
        "member",
        "sheet",
        "nonempty_rows_including_header",
        "raw_column_headers",
    ])?;
    let mut files =
        fs::read_dir("data/raw/thermophysical/20640835")?.collect::<io::Result<Vec<_>>>()?;
    files.sort_by_key(|f| f.path());
    for f in files {
        if f.path().extension().is_none_or(|ext| ext != "xlsx") {
            continue;
        }
        let mut book: Xlsx<_> = open_workbook(f.path())?;
        for sheet in book.sheet_names() {
            let range = book.worksheet_range(&sheet)?;
            let mut nonempty = range
                .rows()
                .filter(|row| row.iter().any(|c| !c.to_string().trim().is_empty()));
            let first = nonempty.next().context("empty DES sheet")?;
            ensure!(!first.is_empty());
            des.serialize((
                f.file_name().to_string_lossy(),
                sheet,
                1 + nonempty.count(),
                first
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("|"),
            ))?;
        }
    }
    des.flush()?;
    let summary = serde_json::to_string_pretty(&coverage)?;
    fs::write(format!("{OUT}/overlap.json"), format!("{summary}\n"))?;
    println!("{summary}");
    Ok(())
}
use std::io;
