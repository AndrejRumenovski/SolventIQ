//! Locked secondary comparison. Solvent-volume molarity is approximate.
use anyhow::{ensure, Result};
use std::collections::BTreeMap as Map;
fn records(f: &str) -> Result<Vec<csv::StringRecord>> {
    Ok(csv::Reader::from_path(f)?
        .records()
        .collect::<csv::Result<_>>()?)
}
fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}
fn main() -> Result<()> {
    let mut sp = Map::new();
    for r in records("data/processed/phase_4e/solprop.csv")? {
        ensure!(sp
            .insert(r[0].parse::<usize>()?, r[1].parse::<f64>()?)
            .is_none());
    }
    let mut rho = Map::new();
    for r in records("data/raw/22648301/BigSolDBv2.2_densities.csv")? {
        if r[1].trim().replace(',', ".").parse::<f64>()? == 298.15 {
            rho.entry(r[0].to_string())
                .or_insert_with(Vec::new)
                .push(r[2].trim().replace(',', ".").parse::<f64>()?);
        }
    }
    let mut fast = Map::new();
    for r in records("data/processed/phase_2/final/fastsolv.csv")? {
        fast.insert(
            r[0].parse::<usize>()?,
            (r[3].parse::<f64>()?, &r[1] == "True"),
        );
    }
    let mut forest = Map::new();
    for r in records("data/processed/phase_2/final/blind.csv")? {
        if &r[0] == "extended" && &r[3] == "false" {
            forest.insert(
                r[1].parse::<usize>()?,
                (r[5].parse::<f64>()?, r[2].parse::<usize>()?),
            );
        }
    }
    let mut plain = Map::new();
    for r in records("data/processed/phase_4e/final.csv")? {
        if &r[0] == "plain" && &r[3] == "0" {
            plain.insert(r[1].parse::<usize>()?, r[5].parse::<f64>()?);
        }
    }
    let unique = std::env::args().any(|a| a == "--single");
    let mut kept = vec![];
    let (mut density, mut invalid, mut discrepancy) = (0, 0, 0f64);
    for (i, item) in csv::Reader::from_path("data/raw/22648301/BigSolDBv2.2.csv")?
        .records()
        .enumerate()
    {
        let id = i + 1;
        let Some(&score) = sp.get(&id) else { continue };
        let r = item?;
        ensure!(r[1].parse::<f64>()? == 298.15);
        let Some(v) = rho.get(&r[2]) else {
            density += 1;
            continue;
        };
        if unique && v.len() != 1 {
            density += 1;
            continue;
        }
        let mut sorted = v.clone();
        sorted.sort_by(f64::total_cmp);
        let density_g_cc = (sorted[sorted.len() / 2] + sorted[(sorted.len() - 1) / 2]) / 2.;
        ensure!(density_g_cc > 0. && density_g_cc.is_finite());
        let m = solventiq_chemistry::features(&r[3])?.descriptors[0];
        let logs = |x: f64| (1000. * density_g_cc * x / ((1. - x) * m)).log10();
        if r[6].trim().is_empty() {
            invalid += 1;
            continue;
        }
        let truth = r[6].parse::<f64>()?;
        let diff = (truth - logs(r[4].parse()?)).abs();
        discrepancy = discrepancy.max(diff);
        let (ext, g) = forest[&id];
        let (fa, legacy) = fast[&id];
        let errs = [
            score,
            logs(10f64.powf(fa)),
            logs(10f64.powf(ext)),
            logs(10f64.powf(plain[&id])),
        ]
        .map(|x| (x - truth).abs());
        if !errs.iter().all(|x| x.is_finite()) {
            invalid += 1;
            continue;
        }
        kept.push((g, legacy, errs));
    }
    println!("ambient {} excluded for missing or ambiguous density {} invalid {} kept {} max source log discrepancy {}",sp.len(),density,invalid,kept.len(),discrepancy);
    ensure!(sp.len() == kept.len() + density + invalid);
    let mut w = csv::Writer::from_path(if unique {
        "benchmarks/phase_4e/ambient_single.csv"
    } else {
        "benchmarks/phase_4e/ambient.csv"
    })?;
    w.write_record(
        "scope,model,rows,groups,mae_log_molar,rmse,macro,worst,delta_sp,lower,upper".split(','),
    )?;
    for all in [true, false] {
        for (i, arm) in ["SolProp", "FastSolv-mapped", "extended", "plain"]
            .into_iter()
            .enumerate()
        {
            let mut groups = Map::new();
            let mut e = vec![];
            for &(g, old, a) in &kept {
                if all || !old {
                    let v = groups.entry(g).or_insert((0., 0., 0.));
                    v.0 += a[i];
                    v.1 += a[i] - a[0];
                    v.2 += 1.;
                    e.push(a[i]);
                }
            }
            let g = groups.into_values().collect::<Vec<_>>();
            ensure!(!g.is_empty());
            let mut state = 4219u64;
            let mut boot = vec![];
            for _ in 0..10000 {
                let (mut s, mut n) = (0., 0.);
                for _ in &g {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    let v = g[state as usize % g.len()];
                    s += v.1;
                    n += v.2;
                }
                boot.push(s / n);
            }
            boot.sort_by(f64::total_cmp);
            let macro_err = g.iter().map(|v| v.0 / v.2).collect::<Vec<_>>();
            w.serialize((
                if all { "all" } else { "outside_v1" },
                arm,
                e.len(),
                g.len(),
                mean(&e),
                (e.iter().map(|x| x * x).sum::<f64>() / e.len() as f64).sqrt(),
                mean(&macro_err),
                macro_err.iter().copied().fold(0., f64::max),
                g.iter().map(|v| v.1).sum::<f64>() / e.len() as f64,
                boot[250],
                boot[9749],
            ))?;
        }
    }
    Ok(w.flush()?)
}
