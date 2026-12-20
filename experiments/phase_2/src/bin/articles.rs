//! Article-specific, manual column assignment. Never use model columns.
use anyhow::{ensure, Result};
use serde_json::json;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
const E: &str = "PMC12156870";
const S: &str = "PMC12430001";
const T: &str = "PMC13801867";
fn main() -> Result<()> {
    let mut raw = vec![];
    for (p, j) in [(solventiq_core::PURE, 8), (solventiq_core::MIX, 13)] {
        for r in csv::Reader::from_path(p)?.records() {
            let r = r?;
            let n = match &r[j] {
                "Erythromycin thiocyanate dihydrate" => E,
                "Sulfamethazine" => S,
                "Tetracycline" => T,
                _ => continue,
            };
            raw.push((
                n,
                r[1].parse::<f64>()?,
                r[if j == 8 { 4 } else { 2 }].parse::<f64>()?,
            ));
        }
    }
    let mut w = csv::Writer::from_path("research/phase_2/journal_measurements.csv")?;
    w.write_record([
        "pmc",
        "table",
        "row",
        "column",
        "solvent1",
        "solvent2",
        "basis",
        "z1",
        "kelvin",
        "mole_fraction",
        "uncertainty",
        "kind",
        "legacy_candidate",
        "flag",
    ])?;
    let mut tables = Map::new();
    let mut keys = Set::new();
    let mut overlaps = 0;
    let mut cited = 0;
    let mut repeats = 0;
    for r in csv::Reader::from_path("data/processed/phase_2/tables.csv")?.records() {
        let r = r?;
        tables.insert(
            (
                r[0].to_string(),
                r[1].parse::<usize>()?,
                r[2].parse::<usize>()?,
            ),
            r[3].split('|').map(String::from).collect::<Vec<_>>(),
        );
    }
    let mut mixes = Map::<_, Map<_, Vec<(f64, f64)>>>::new();
    let mut series = Map::<_, Vec<(f64, f64)>>::new();
    for ((id, tab, i), cells) in &tables {
        let at = |j| &tables[&(id.clone(), *tab, j)];
        let mut emit = |col: usize,
                        a: &str,
                        b: &str,
                        basis: &str,
                        z: f64,
                        t: f64,
                        x: f64,
                        unc: f64,
                        kind: &str,
                        flag: &str|
         -> Result<()> {
            ensure!(x > 0. && x < 1. && (0.0..=1.0).contains(&z));
            let duplicate = raw.iter().any(|&(m, t0, x0)| {
                id == m && (t - t0).abs() < 0.001 && (x / x0 - 1.).abs() < 0.000001
            });
            overlaps += usize::from(duplicate);
            cited += usize::from(!flag.is_empty());
            let key = if z == 1. {
                a.to_string()
            } else if z == 0. {
                b.to_string()
            } else {
                format!("{a}-{b}-{z}")
            };
            if !keys.insert((id, key, t.to_bits())) {
                repeats += 1
            }
            w.serialize((
                id, tab, i, col, a, b, basis, z, t, x, unc, kind, duplicate, flag,
            ))?;
            if b.is_empty() {
                series
                    .entry(a.to_string())
                    .or_default()
                    .push((t, x.log10()))
            } else {
                mixes
                    .entry(format!("{id}_table{tab}_{basis}"))
                    .or_default()
                    .entry(t.to_bits())
                    .or_default()
                    .push((z, x.log10()));
            }
            Ok(())
        };
        match (id.as_str(), tab, *i) {
            (E, 1, 3..=61) if (i - 2) % 10 != 0 => emit(
                1,
                &at(2 + (i - 2) / 10 * 10)[0],
                "",
                "pure",
                1.,
                cells[0].parse()?,
                cells[1].parse::<f64>()? / 1000.,
                0.05,
                "relative standard",
                "",
            )?,
            (E, 2 | 3, 3..=64) if (i - 2) % 7 != 0 => emit(
                1,
                if *tab == 2 { "methanol" } else { "n-propanol" },
                "water",
                "mole",
                cells[0].parse()?,
                at(2 + (i - 2) / 7 * 7)[0]
                    .split_whitespace()
                    .nth(2)
                    .unwrap()
                    .parse()?,
                cells[1].parse::<f64>()? / 1000.,
                0.05,
                "relative standard",
                "",
            )?,
            (S, 1, 3..=23 | 26..=46) => {
                for (j, t) in at(if *i < 24 { 2 } else { 25 })
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| !s.is_empty())
                {
                    let v: Vec<_> = cells[j + 1].split_whitespace().collect();
                    ensure!(v[1] == "±");
                    emit(
                        j + 1,
                        "acetonitrile",
                        "ethanol",
                        "mass",
                        cells[0].parse()?,
                        t.parse()?,
                        v[0].parse::<f64>()? / 1e4,
                        v[2].parse::<f64>()? / 1e4,
                        "SD",
                        v.get(3).copied().unwrap_or(""),
                    )?;
                }
            }
            (T, 1, 3..=13) => {
                for (j, t) in at(2).iter().enumerate() {
                    let x = cells[j + 1].replace(" × 10−", "e-").parse()?;
                    emit(
                        j + 1,
                        "1,4-dioxane",
                        "water",
                        "mass",
                        cells[0].parse()?,
                        t.parse()?,
                        x,
                        0.025,
                        "average relative",
                        "",
                    )?;
                }
            }
            _ => {}
        }
    }
    ensure!(keys.len() + repeats == 439);
    let mut out = Map::new();
    for (label, sweeps) in mixes {
        let mut sums = [0.; 3];
        let mut n = 0;
        for v in sweeps.values() {
            let a = v[0];
            let b = v.last().unwrap();
            ensure!(a.0 == 0. && b.0 == 1.);
            let &(mid, y) = v
                .iter()
                .min_by(|x, y| (x.0 - 0.5).abs().total_cmp(&(y.0 - 0.5).abs()))
                .unwrap();
            let line = |z: f64| a.1 + z * (b.1 - a.1);
            for &(z, r) in &v[1..v.len() - 1] {
                if z == mid {
                    continue;
                }
                let seg = if z < mid {
                    a.1 + z / mid * (y - a.1)
                } else {
                    b.1 + (1. - z) / (1. - mid) * (y - b.1)
                };
                for (d, p) in sums.iter_mut().zip([
                    line(z),
                    line(z) + (y - line(mid)) * z * (1. - z) / (mid * (1. - mid)),
                    seg,
                ]) {
                    *d += (p - r).abs();
                }
                n += 1;
            }
        }
        out.insert(label,json!({"sweeps":sweeps.len(),"queries":n,"endpoint":sums[0]/n as f64,"one_excess":sums[1]/n as f64,"one_segment":sums[2]/n as f64}));
    }
    let mut err = [0.; 2];
    for v in series.values() {
        let (t, y) = v[0];
        let (m, a) = v[4];
        let (h, b) = v[8];
        for (d, f) in err.iter_mut().zip([1., h / t]) {
            *d += (a + (b - a) * (t - m) / (h - m) * f - y).abs();
        }
    }
    let result = json!({"table_cells":keys.len()+repeats,"unique_conditions":keys.len(),"repeated_endpoint_conditions":repeats,"legacy_name_temperature_value_candidates":overlaps,"footnote_flags":cited,"pure_cold_direct":err[0]/6.,"pure_cold_inverse":err[1]/6.,"mixtures":out});
    std::fs::write(
        "research/phase_2/journal_results.json",
        serde_json::to_string_pretty(&result)?,
    )?;
    println!("{result}");
    Ok(())
}
