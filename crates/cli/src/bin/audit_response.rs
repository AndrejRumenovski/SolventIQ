//! Post hoc controls requested by independent review. Does not alter fitted models.
use anyhow::{ensure, Result};
use solventiq_core::{fold, Components, PURE};
use solventiq_uncertainty::upper;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
fn main() -> Result<()> {
    let mut e = 0.;
    let mut n = 0;
    for r in csv::Reader::from_path("experiments/transfer/identified/predictions.csv")?.records() {
        let r = r?;
        if &r[5] != "test" {
            continue;
        }
        let v = |i: usize| r[i].parse::<f64>().unwrap();
        let p = v(10).log10() + (v(11).log10() - v(10).log10()) * (v(6) - v(7)) / (v(8) - v(7));
        e += (p - v(9).log10()).abs();
        n += 1;
    }
    let mut keys = Map::new();
    let mut ok = Set::new();
    for r in csv::Reader::from_path("research/identity/independent_reference.csv")?.records() {
        let r = r?;
        keys.insert(r[0].to_string(), r[3].to_string());
    }
    for r in csv::Reader::from_path("research/identity/molecule_validation_results.csv")?.records()
    {
        let r = r?;
        if &r[9] == "ok" {
            ok.insert(r[0].to_string());
        }
    }
    let g = Components::read_pure()?;
    let mut training = Set::new();
    let mut ord = Map::new();
    for (i, r) in csv::Reader::from_path(PURE)?.records().enumerate() {
        let r = r?;
        if !ok.contains(&r[0]) || !ok.contains(&r[3]) {
            continue;
        }
        let k = &keys[&r[0]];
        ensure!(!k.is_empty());
        let part = fold(g.key(&r[0]));
        if part > 1 {
            training.insert(k);
        } else {
            ord.insert(i + 1, (part, k));
        }
    }
    let (mut contaminated, mut calkeys, mut testkeys) = (Set::new(), Set::new(), Set::new());
    let (mut cal, mut test) = (Map::<usize, f64>::new(), Map::<usize, f64>::new());
    let mut cal_counts = Map::<usize, usize>::new();
    for row in csv::Reader::from_path("data/processed/ml/joint_predictions.csv")?.records() {
        let r = row?;
        let (part, k) = ord.remove(&r[0].parse::<usize>()?).unwrap();
        ensure!(part == r[1].parse::<u64>()?);
        let group = r[2].parse::<usize>()?;
        let err = (r[4].parse::<f64>()? - r[10].parse::<f64>()?).abs();
        let max = if part == 1 {
            if training.contains(k) {
                contaminated.insert(group);
            }
            calkeys.insert(k);
            *cal_counts.entry(group).or_default() += 1;
            cal.entry(group).or_default()
        } else {
            testkeys.insert(k);
            test.entry(group).or_default()
        };
        *max = max.max(err);
    }
    ensure!(ord.is_empty() && testkeys.is_disjoint(&training) && testkeys.is_disjoint(&calkeys));
    let excluded: usize = contaminated.iter().map(|g| cal_counts[g]).sum();
    let raw = upper(&cal.values().copied().collect::<Vec<_>>(), 0.9).map_err(anyhow::Error::msg)?;
    cal.retain(|g, _| !contaminated.contains(g));
    let rad = upper(&cal.values().copied().collect::<Vec<_>>(), 0.9).map_err(anyhow::Error::msg)?;
    let result = serde_json::json!({"identified_series":n,"direct_temperature_mae":e/n as f64,"overlap":training.intersection(&calkeys).collect::<Vec<_>>(),"excluded_groups":contaminated,"removed_rows":excluded,"cal_groups_retained":cal.len(),"test_group_count":test.len(),"test_overlap":0,"original_radius":raw,"clean_radius":rad,"clean_coverage":test.values().filter(|&&x|x<=rad).count() as f64/test.len() as f64});
    std::fs::write(
        "reports/audit_response.json",
        serde_json::to_string_pretty(&result)?,
    )?;
    println!("{result:#}");
    Ok(())
}
