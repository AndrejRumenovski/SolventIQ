//! Private audit of differently sourced values. Do not merge targets.
use anyhow::{ensure, Result};
use calamine::{open_workbook_auto, DataType, Reader};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
const DIR: &str = "data/raw/phase_4bcd";
fn main() -> Result<()> {
    let mut sources = Set::new();
    let mut pairs = Set::new();
    let mut solutes = Set::new();
    for (p, j) in [(solventiq_core::PURE, 12), (solventiq_core::MIX, 17)] {
        for r in csv::Reader::from_path(p)?.records() {
            let r = r?;
            sources.insert(r[j].trim().to_lowercase());
            solutes.insert(r[0].to_owned());
            if j == 12 {
                pairs.insert((r[0].to_owned(), r[3].to_owned()));
            }
        }
    }
    let mut audit = csv::Writer::from_path("benchmarks/phase_4bcd/quality.csv")?;
    audit.write_record([
        "source",
        "records",
        "distinct_rows",
        "distinct_component_tuples",
        "doi_labels",
        "legacy_doi_hits",
    ])?;
    for (name, start, end) in [
        ("heat_capacity.csv", 4, 8),
        ("heat_of_fusion.csv", 0, 4),
        ("thermal_conductivity_.csv", 2, 4),
        ("Viscosity.xlsx", 3, 6),
        ("density.xlsx", 3, 6),
        ("electrical conductivity.xlsx", 3, 6),
        ("solubility of CO2.xlsx", 2, 4),
        ("DISSOLVE2-ANIONS.csv", 1, 4),
    ] {
        let p = format!("{DIR}/{name}");
        let data = if name.ends_with("xlsx") {
            let mut b = open_workbook_auto(p)?;
            b.worksheet_range_at(0)
                .unwrap()?
                .rows()
                .skip(1)
                .map(|r| r.iter().map(|v| v.to_string()).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        } else {
            let path = if name.starts_with("DISSOLVE") {
                "data/processed/phase_4bcd/anions.csv".to_owned()
            } else {
                p
            };
            csv::Reader::from_path(path)?
                .byte_records()
                .map(|r| {
                    Ok(r?
                        .iter()
                        .map(|b| String::from_utf8_lossy(b).to_string())
                        .collect::<Vec<_>>())
                })
                .collect::<Result<Vec<_>>>()?
        };
        let mut systems = Set::new();
        let mut refs = Set::new();
        let mut same = Set::new();
        for row in &data {
            let mut keys: Vec<_> = row[start..end]
                .iter()
                .enumerate()
                .filter(|(i, s)| !s.trim().is_empty() && !(name.starts_with("DISSOLVE") && *i == 1))
                .map(|(_, x)| x.trim())
                .collect();
            keys.sort();
            if !keys.is_empty() {
                systems.insert(keys);
            }
            for s in row {
                if let Some((_, doi)) = s.split_once("doi.org/") {
                    refs.insert(doi.trim().to_lowercase());
                }
            }
            same.insert(row);
        }
        audit.serialize((
            name,
            data.len(),
            same.len(),
            systems.len(),
            refs.len(),
            refs.intersection(&sources).count(),
        ))?;
    }
    audit.flush()?;
    let mut b = open_workbook_auto(format!("{DIR}/leeds.xlsx"))?;
    let t = b.worksheet_range("Tc,l & Te")?;
    let mut table = Map::<(usize, usize), Vec<(f64, f64)>>::new();
    let mut n = 0;
    for r in t.rows().skip(3) {
        let key = r[2].to_string();
        if !key.is_empty() {
            n = key.trim_start_matches('C').parse().unwrap_or(0);
        }
        if !(16..=23).contains(&n) {
            continue;
        }
        for j in [3, 8] {
            if let (Some(x), Some(temp)) = (r[j].as_f64(), r[j + 3].as_f64()) {
                ensure!(x > 0. && x < 1. && temp > -273.15);
                table
                    .entry((n, j))
                    .or_default()
                    .push((temp + 273.15, x.log10()));
            }
        }
    }
    ensure!(table.len() == 16, "check source markers {:?}", table.keys());
    let mut out = csv::Writer::from_path("benchmarks/phase_4bcd/leeds.csv")?;
    out.write_record([
        "carbon",
        "solvent",
        "task",
        "legacy_solute",
        "legacy_pair",
        "points",
        "t",
        "t1",
        "t2",
        "y",
        "y1",
        "y2",
        "direct",
        "inverse",
    ])?;
    for ((carbon, j), mut a) in table {
        a.sort_by(|x, y| x.0.total_cmp(&y.0));
        let s = "C".repeat(carbon);
        let v = if j == 3 { "Cc1ccccc1" } else { "CCCCCCCCCCCC" };
        if a.len() != 5
            || !a.windows(2).all(|z| z[0].0 < z[1].0)
            || a.iter().map(|z| z.1.to_bits()).collect::<Set<_>>().len() != 5
        {
            eprintln!("incompatible C{carbon} {v} count {}", a.len());
            continue;
        }
        for (task, i, k) in [("middle", 2, 0), ("cold", 0, 2)] {
            let (t, y) = a[i];
            let (u, p) = a[k];
            let (w, q) = a[4];
            let direct = p + (q - p) * (t - u) / (w - u);
            let inverse = p + (q - p) * (1. / t - 1. / u) / (1. / w - 1. / u);
            ensure!(direct < 0. && inverse < 0.);
            out.serialize((
                carbon,
                v,
                task,
                solutes.contains(&s),
                pairs.contains(&(s.clone(), v.to_string())),
                a.len(),
                t,
                u,
                w,
                y,
                p,
                q,
                direct,
                inverse,
            ))?;
        }
    }
    println!(
        "Legacy exact DOI match {}",
        sources.contains("10.1016/j.fluid.2022.113705")
    );
    out.flush()?;
    Ok(())
}
