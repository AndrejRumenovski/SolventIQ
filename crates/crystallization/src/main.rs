//! Retrospective equilibrium diagnostics only. See research/crystallization/protocol.md.
use anyhow::{ensure, Result};
use serde_json::{json, Value};
use solventiq_crystallization::*;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
const OUT: &str = "research/crystallization";
fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    (v[v.len() / 2] + v[(v.len() - 1) / 2]) * 0.5
}
fn pure(mw: &Map<String, f64>) -> Result<Value> {
    let mut rows = csv::Reader::from_path("experiments/transfer/identified/predictions.csv")?;
    ensure!(rows.headers()?.get(9) == Some("observed_cold_x"));
    let mut w = csv::Writer::from_path(format!("{OUT}/cooling.csv"))?;
    w.write_record([
        "P1c_ordinal",
        "equilibrium_fraction",
        "at_80pct_loading",
        "primary_kg_per_kg_crystals",
        "low_signed",
        "high_signed",
        "middle_log10_error",
        "naive_minus_signed",
    ])?;
    let (mut base, mut reduced, mut charge) = (vec![], vec![], vec![]);
    let (
        mut stress_invalid,
        mut straddles,
        mut different,
        mut comparable,
        mut no_product,
        mut reduced_no_product,
    ) = (0, 0, 0, 0, 0, 0);
    let (mut err, mut max_diff, mut max_residual, mut naive) = (0., 0f64, 0f64, 0.);
    let mut panels = Map::<_, Vec<(String, f64, Option<f64>)>>::new();
    for (i, rec) in rows.records().enumerate() {
        let r = rec?;
        if &r[5] != "test" {
            continue;
        }
        let num = |i: usize| r[i].parse::<f64>();
        let (c, m, h) = (num(9)?, num(10)?, num(11)?);
        let (tc, tm, th) = (num(6)?, num(7)?, num(8)?);
        let b = cooling(h, c, 1., 1.)?;
        let r80 = cooling(h, c, 1., 0.8)?.recovery;
        let e = interpolate(&[(tc, c), (th, h)], tm)?.log10() - m.log10();
        let delta = 1. - c / h - b.signed_potential;
        naive += delta.abs();
        max_diff = max_diff.max((num(13)? - b.signed_potential).abs());
        max_residual = max_residual.max((b.crystal_mol + b.final_dissolved_mol - b.feed_mol).abs());
        err += e.abs();
        base.push(b.recovery);
        reduced.push(r80);
        let q = b.solvent_per_product(mw[&r[3]], mw[&r[1]])?;
        if let Some(v) = q {
            charge.push(v)
        } else {
            no_product += 1;
        }
        reduced_no_product += usize::from(r80 == 0.);
        let (lo, hi) = match recovery_bounds(h, c, 1., 0.05) {
            Ok((a, b)) => {
                straddles += usize::from(a <= 0. && b > 0.);
                (Some(a), Some(b))
            }
            Err(_) => {
                ensure!(h.max(c) * 10f64.powf(0.05) >= 1.);
                stress_invalid += 1;
                (None, None)
            }
        };
        panels
            .entry((
                r[0].to_owned(),
                r[1].to_owned(),
                r[2].to_owned(),
                tc.to_bits(),
                th.to_bits(),
            ))
            .or_default()
            .push((r[3].to_owned(), b.recovery, q));
        w.serialize((i + 1, b.recovery, r80, q, lo, hi, e, delta))?;
    }
    w.flush()?;
    ensure!(max_diff < 1e-12 && max_residual < 1e-12 && !base.is_empty() && !charge.is_empty());
    for p in panels
        .values()
        .filter(|p| p.len() >= 3 && p.iter().all(|v| v.2.is_some()))
    {
        let rec = p
            .iter()
            .min_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)))
            .unwrap();
        let low = p
            .iter()
            .min_by(|a, b| a.2.unwrap().total_cmp(&b.2.unwrap()).then(a.0.cmp(&b.0)))
            .unwrap();
        comparable += 1;
        different += usize::from(rec.0 != low.0);
    }
    let n = base.len();
    Ok(
        json!({"series":n,"interpolation_mae_log10":err/n as f64,"naive_abs_error_mean":naive/n as f64,"max_signed_difference":max_diff,"max_mol_residual":max_residual,"median_recovery":median(&mut base),"median_recovery_80pct_loading":median(&mut reduced),"zero_recovery":no_product,"zero_recovery_80pct_loading":reduced_no_product,"stress_invalid":stress_invalid,"stress_cross_zero":straddles,"median_solvent_kg_kg_positive_only":median(&mut charge),"comparable_panels":comparable,"different_min_charge_vs_max_recovery":different}),
    )
}
#[derive(Default)]
struct Count {
    all: usize,
    ties: usize,
    lower: usize,
    no_solids: usize,
    positive: usize,
    sweeps: Set<String>,
}
fn anti(mw: &Map<String, f64>) -> Result<Value> {
    let mut test = Map::new();
    for rec in csv::Reader::from_path("experiments/binary_mixtures/conditional_test.csv")?.records()
    {
        let r = rec?;
        ensure!(test
            .insert(
                r[0].parse::<usize>()?,
                (r[1].to_owned(), r[2].parse::<f64>()?)
            )
            .is_none());
    }
    let mut rd = csv::Reader::from_path("data/raw/18660057/MixtureSolDB.csv")?;
    ensure!(rd.headers()?.get(18) == Some("IsPureSolventEndpoint"));
    let mut ends = Map::<String, [Option<f64>; 2]>::new();
    let mut observations = vec![];
    for (i, r) in rd.records().enumerate() {
        let r = r?;
        if &r[18] != "True" && !test.contains_key(&(i + 1)) {
            continue;
        }
        let mut a = (&r[8], &r[6], r[10].parse::<f64>()?);
        let mut b = (&r[9], &r[7], r[11].parse::<f64>()?);
        if a.0 > b.0 {
            std::mem::swap(&mut a, &mut b);
        }
        let sum = a.2 + b.2;
        ensure!((sum - 1.).abs() <= 1e-8 && a.2 >= 0. && b.2 >= 0.);
        let x = r[2].parse::<f64>()?;
        let key = serde_json::to_string(&(
            &r[0],
            r[17].trim().to_lowercase(),
            r[1].parse::<f64>()?,
            a.0,
            b.0,
            a.1,
            b.1,
            &r[12],
        ))?;
        if &r[18] == "True" {
            let slot = &mut ends.entry(key).or_default()[usize::from(a.2 == 0.)];
            if slot.is_some_and(|v| v != x) {
                *slot = Some(f64::NAN)
            } else {
                *slot = Some(x);
            }
        } else {
            let (basis, log) = &test[&(i + 1)];
            ensure!(basis == &r[12] && (log - x.log10()).abs() < 1e-10);
            observations.push((
                i + 1,
                key,
                x,
                basis.clone(),
                [(a.2 / sum, mw[a.0]), (b.2 / sum, mw[b.0])],
            ));
        }
    }
    ensure!(test.len() == observations.len());
    let mut results = Map::<String, Count>::new();
    let mut w = csv::Writer::from_path(format!("{OUT}/antisolvent.csv"))?;
    w.write_record([
        "mixture_ordinal",
        "basis",
        "primary_x",
        "final_x",
        "primary_mole_fraction",
        "signed_potential",
        "equilibrium_fraction",
    ])?;
    for (id, key, x, basis, comps) in observations {
        let v = results.entry(basis.clone()).or_default();
        v.all += 1;
        let [Some(a), Some(b)] = ends[&key] else {
            anyhow::bail!("missing endpoint")
        };
        ensure!(a.is_finite() && b.is_finite());
        if a == b {
            v.ties += 1;
            continue;
        }
        let j = usize::from(a < b);
        let f = match basis.as_str() {
            "mass" => primary_mole_fraction(comps[j].0, comps[j].1, comps[1 - j].1)?,
            "mole" => comps[j].0,
            _ => anyhow::bail!("bad basis"),
        };
        let primary = a.max(b);
        let z = antisolvent(primary, x, 1., 1., f)?;
        v.sweeps.insert(key);
        v.lower += usize::from(x < primary);
        v.no_solids += usize::from(x < primary && z.recovery == 0.);
        v.positive += usize::from(z.recovery > 0.);
        w.serialize((id, basis, primary, x, f, z.signed_potential, z.recovery))?;
    }
    w.flush()?;
    let mut out = json!({});
    for (k, v) in results {
        ensure!(v.lower == v.no_solids + v.positive);
        out[k] = json!({"rows":v.all,"tied_endpoints":v.ties,"sweeps_without_ties":v.sweeps.len(),"lower_x":v.lower,"lower_x_but_zero_product":v.no_solids,"positive":v.positive});
    }
    Ok(out)
}
fn main() -> Result<()> {
    let mut mw = Map::new();
    for r in csv::Reader::from_path("research/identity/molecule_validation_results.csv")?.records()
    {
        let r = r?;
        if &r[9] == "ok" {
            mw.insert(r[0].to_owned(), r[12].parse::<f64>()?);
        }
    }
    let output =
        serde_json::to_string_pretty(&json!({"cooling":pure(&mw)?,"antisolvent":anti(&mw)?}))?;
    std::fs::write(format!("{OUT}/results.json"), &output)?;
    println!("{output}");
    Ok(())
}
