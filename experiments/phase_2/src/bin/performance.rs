use anyhow::Result;
use rayon::prelude::*;
use solventiq_thermodynamics::{DeltaCpJPerMolK, Fusion, JoulePerMol, Kelvin};
use std::{hint::black_box, time::Instant};
fn timed<T>(task: &str, n: usize, mut f: impl FnMut() -> T) {
    black_box(f());
    let mut times: Vec<_> = (0..7)
        .map(|_| {
            let start = Instant::now();
            black_box(f());
            start.elapsed().as_secs_f64()
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!(
        "{task},{n},{},{},{}",
        times[3],
        n as f64 / times[3],
        times[3] * 1e9 / n as f64
    );
}
fn main() -> Result<()> {
    let series = csv::Reader::from_path("data/processed/phase_2/final/menus.csv")?
        .records()
        .map(|r| -> Result<_> {
            let r = r?;
            Ok((r[8].parse::<f64>()?, 10f64.powf(r[6].parse()?)))
        })
        .collect::<Result<Vec<_>>>()?;
    let balance = |&(h, x): &(f64, f64)| {
        solventiq_crystallization::cooling(h, x, 1., 1.)
            .unwrap()
            .recovery
    };
    let input: Vec<_> = series.iter().copied().cycle().take(180200).collect();
    let cpu: Vec<_> = input.iter().map(balance).collect();
    let parallel: Vec<_> = input.par_iter().map(balance).collect();
    assert_eq!(cpu, parallel);
    println!("task,items,median_s,per_s,ns_per_item");
    timed("balance_1", input.len(), || {
        input.iter().map(balance).collect::<Vec<_>>()
    });
    timed("balance_rayon", input.len(), || {
        input.par_iter().map(balance).collect::<Vec<_>>()
    });
    let solid = Fusion {
        melting: Kelvin::new(400.)?,
        heat: JoulePerMol::new(23000.)?,
        delta_cp: DeltaCpJPerMolK::new(0.)?,
    };
    timed("ideal", input.len(), || {
        input
            .iter()
            .map(|p| {
                solid
                    .ln_activity(Kelvin::new(273. + p.0 * 50.).unwrap())
                    .unwrap()
            })
            .sum::<f64>()
    });
    timed("group_quantile", 2000, || {
        for _ in 0..2000 {
            black_box(solventiq_uncertainty::upper(black_box(&cpu[..250]), 0.9).unwrap());
        }
    });
    let names = csv::Reader::from_path("research/identity/independent_reference.csv")?
        .records()
        .map(|r| r.unwrap()[0].to_string())
        .collect::<Vec<_>>();
    let encode = |s: &String| solventiq_chemistry::features(s).ok();
    timed("features_1", names.len(), || {
        names.iter().map(encode).collect::<Vec<_>>()
    });
    timed("features_rayon", names.len(), || {
        names.par_iter().map(encode).collect::<Vec<_>>()
    });
    Ok(())
}
