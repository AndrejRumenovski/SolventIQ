//! Measure both in-cache inference and parallel scheduling under identical input.
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use rayon::prelude::*;
use solventiq_cli::predict;
use std::hint::black_box;
fn curves(c: &mut Criterion) {
    let rows = csv::Reader::from_path(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../experiments/transfer/predictions.csv"
    ))
    .unwrap()
    .records()
    .map(|r| {
        let r = r.unwrap();
        let num = |j: usize| r[j].parse::<f64>().unwrap();
        (num(6), (num(7), num(10)), (num(8), num(11)))
    })
    .collect::<Vec<_>>();
    let (cold, middle, hot) = rows[0];
    c.bench_function("cold_log10", |b| {
        b.iter(|| predict(black_box(cold), black_box(middle), black_box(hot)).unwrap())
    });
    let mut g = c.benchmark_group("series");
    g.throughput(Throughput::Elements(rows.len() as u64));
    let eval =
        |&(cold, middle, hot): &(f64, (f64, f64), (f64, f64))| predict(cold, middle, hot).unwrap();
    let serial = || black_box(&rows).iter().map(eval).collect::<Vec<_>>();
    g.bench_function("sequential", |b| b.iter(serial));
    for n in [1, 4, 12] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(n)
            .build()
            .unwrap();
        let run = || pool.install(|| black_box(&rows).par_iter().map(eval).collect::<Vec<_>>());
        assert_eq!(serial(), run());
        g.bench_function(format!("rayon-{n}"), |b| b.iter(run));
    }
    g.finish();
}
criterion_group! {name=benches;config=Criterion::default().sample_size(50);targets=curves}
criterion_main!(benches);
