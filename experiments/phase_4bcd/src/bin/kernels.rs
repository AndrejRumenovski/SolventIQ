#[allow(dead_code)]
#[path = "../../../../crates/crystallization/src/lib.rs"]
mod solventiq_crystallization;
use anyhow::{ensure, Result};
use rayon::prelude::*;
use solventiq_review::{
    condition::{Member, Panel},
    registry::Curve,
};
use solventiq_thermodynamics::*;
use std::{hint::black_box as bb, time::Instant};
fn run(name: &str, n: usize, threads: usize, mut f: impl FnMut() -> f64) {
    let target = f();
    assert!(target.is_finite());
    for j in 1..=9 {
        let t = Instant::now();
        let answer = bb(f());
        let ns = t.elapsed().as_nanos();
        assert_eq!(answer, target);
        println!("{name},{n},{threads},{j},{ns},{answer:.15e}");
    }
}
fn main() -> anyhow::Result<()> {
    println!("kernel,n,threads,rep,ns,result");
    let temp = Kelvin::new(310.)?;
    let gas = Nrtl {
        b12_k: -121.2691 * 4.184 / R,
        b21_k: 1337.8574 * 4.184 / R,
        alpha: 0.2974,
    };
    let fast = gas.prepare(temp)?;
    let solid = Fusion {
        heat: JoulePerMol::new(23000.)?,
        melting: Kelvin::new(400.)?,
        delta_cp: DeltaCpJPerMolK::new(0.)?,
    };
    let mix = |i: usize| MoleFraction::new((i % 999 + 1) as f64 / 1000.).unwrap();
    let brackets = [MoleFraction::new(1e-10)?, MoleFraction::new(1.)?];
    let root = solid.solve(temp, &gas, brackets, 100)?;
    ensure!(
        root == solid.solve(temp, &fast, brackets, 100)?
            && solid.residual(temp, root, &fast)?.abs() < 1e-10
    );
    for a in 0..999 {
        ensure!(gas.ln_gamma(temp, mix(a))? == fast.ln_gamma(temp, mix(a))?)
    }
    let n = 100000;
    run("nrtl", n, 1, || {
        (0..n)
            .map(|i| bb(gas).ln_gamma(temp, mix(i)).unwrap())
            .sum()
    });
    run("prepared", n, 1, || {
        (0..n)
            .map(|i| bb(fast).ln_gamma(temp, mix(i)).unwrap())
            .sum()
    });
    run("solve", 10000, 1, || {
        (0..10000)
            .map(|_| solid.solve(temp, bb(&gas), brackets, 100).unwrap().value())
            .sum()
    });
    run("prepared_solve", 10000, 1, || {
        (0..10000)
            .map(|_| solid.solve(temp, bb(&fast), brackets, 100).unwrap().value())
            .sum()
    });
    for (key, curve) in [("linear", Curve::Kelvin), ("inverse", Curve::Reciprocal)] {
        run(key, n, 1, || {
            (0..n)
                .map(|i| {
                    let f = bb((i % 1000) as f64 / 1000.);
                    10f64.powf(-3. + curve.fraction(f, 320., 270. + 50. * f))
                })
                .sum()
        });
    }
    let sm = [
        "CCO",
        "O",
        "CC(C)O",
        "CCOC(C)=O",
        "CC#N",
        "CO",
        "CCCCO",
        "Cc1ccccc1",
        "C1CCCCC1",
        "CCOCC",
        "ClCCl",
        "CCC",
        "CC(C)=O",
    ];
    let feats = sm
        .iter()
        .map(|s| solventiq_chemistry::features(s))
        .collect::<Result<Vec<_>>>()?;
    let members = sm
        .iter()
        .enumerate()
        .map(|(i, &s)| Member {
            solvent: &feats[i],
            solvent_id: s,
            baseline_log10: -2.,
        })
        .collect::<Vec<_>>();
    run("parse", 1000, 1, || {
        (0..1000)
            .map(|i| {
                solventiq_chemistry::graph(bb(sm[i % 13]))
                    .unwrap()
                    .atom_count() as f64
            })
            .sum()
    });
    run("parse_features_fp", 1000, 1, || {
        (0..1000)
            .map(|i| bb(solventiq_chemistry::features(bb(sm[i % 13])).unwrap()).descriptors[0])
            .sum()
    });
    run("conditional_10", 1000, 1, || {
        (0..1000)
            .map(|_| {
                let mut p = Panel::new(bb(&members), 3).unwrap();
                for i in 3..13 {
                    p.observe(i, -3. + i as f64 / 10.).unwrap();
                }
                p.estimate(0).unwrap().gp
            })
            .sum()
    });
    let scores = (0..200).map(|i| i as f64 / 97.).collect::<Vec<_>>();
    run("conformal", 10000, 1, || {
        (0..10000)
            .map(|_| solventiq_uncertainty::upper(bb(&scores), 0.9).unwrap())
            .sum()
    });
    let mut raw = Vec::new();
    for r in csv::Reader::from_path(solventiq_core::PURE)?
        .records()
        .take(1000)
    {
        raw.push(r?)
    }
    for size in [1000, 10000, 100000, 1000000] {
        let mut w = csv::Writer::from_writer(Vec::new());
        for r in raw.iter().cycle().take(size) {
            w.write_record(r)?;
        }
        let bytes = w.into_inner()?;
        run("stream_csv_x", size, 1, || {
            let mut rdr = csv::ReaderBuilder::new()
                .has_headers(false)
                .from_reader(bytes.as_slice());
            let mut rec = csv::StringRecord::new();
            let mut sum = 0.;
            let mut count = 0;
            while rdr.read_record(&mut rec).unwrap() {
                let x = rec[4].parse::<f64>().unwrap();
                assert!(x > 0. && x < 1.);
                sum += x;
                count += 1;
            }
            assert_eq!(count, size);
            sum
        });
    }
    let mut ref_values = vec![];
    for threads in [1, 2, 4, 6, 8, 12] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()?;
        for (ix, n) in [1000, 100000, 1000000].into_iter().enumerate() {
            let mut output = vec![0.; n];
            let mut f = || {
                pool.install(|| {
                    output.par_iter_mut().enumerate().for_each(|(i, v)| {
                        let h = 0.05 + mix(i).value() / 20.;
                        *v = solventiq_crystallization::cooling(h, 0.01, 10., 1.)
                            .unwrap()
                            .recovery;
                    })
                });
                output.iter().sum::<f64>()
            };
            let sum = f();
            if threads == 1 {
                ref_values.push(sum)
            } else {
                ensure!(ref_values[ix] == sum)
            }
            run("batch_cooling", n, threads, f);
        }
    }
    Ok(())
}
