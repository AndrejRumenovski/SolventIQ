//! Report medians of complete alternating pairs. Only pair zero is a warm-up.
use anyhow::{ensure, Result};
use std::collections::BTreeMap;
fn median(mut x: Vec<f64>) -> f64 {
    x.sort_by(f64::total_cmp);
    x[x.len() / 2]
}
fn summary(file: &str, n: usize) -> Result<[f64; 7]> {
    let mut pairs = BTreeMap::new();
    let mut hash = String::new();
    for row in csv::Reader::from_path(file)?.records() {
        let r = row?;
        if r[0].parse::<usize>()? != n {
            continue;
        }
        let k = r[1].parse::<usize>()?;
        if hash.is_empty() {
            hash = r[12].to_owned()
        }
        ensure!(r[12] == hash && k < 10 && matches!(&r[2], "old" | "new"));
        let idx = usize::from(&r[2] == "new");
        let v = pairs.entry(k).or_insert([[0.; 2]; 2]);
        ensure!(v[idx][0] == 0.);
        v[idx] = [r[3].parse::<f64>()? / 1e6, r[6].parse()?];
    }
    ensure!(pairs.len() == 10 && pairs.values().flatten().flatten().all(|&v| v > 0.));
    let all = |i: usize, j: usize| median((1..10).map(|k| pairs[&k][i][j]).collect());
    let mut ratios: Vec<_> = (1..10).map(|k| pairs[&k][0][0] / pairs[&k][1][0]).collect();
    ratios.sort_by(f64::total_cmp);
    Ok([
        all(0, 0),
        all(1, 0),
        all(0, 1),
        all(1, 1),
        ratios[0],
        ratios[4],
        ratios[8],
    ])
}
fn main() -> Result<()> {
    let mut out = csv::Writer::from_path("reports/phase_4f/PERFORMANCE.csv")?;
    out.write_record("rows,archived_BCD_ms,previous_ms,new_ms,speedup_ratio_medians,previous_kib,new_kib,min_pair_speedup,median_pair_speedup,max_pair_speedup,competitor_ms,agreement,conditions".split(','))?;
    for n in [22, 1000, 5000, 20000] {
        let hist = summary("benchmarks/phase_4bcd/release_pairs.csv", n)?;
        let [a, b, c, d, l, m, h] = summary("benchmarks/phase_4e/pairs.csv", n)?;
        out.serialize((
            n,
            hist[1],
            a,
            b,
            a / b,
            c,
            d,
            l,
            m,
            h,
            "NA",
            "same default outputs",
            "warm cache tmpfs Linux CPU CLI 9 pairs after warmup including PDF and JSON",
        ))?;
        if n == 20000 {
            ensure!(b <= 1.15 * a, "20k regression requires investigation")
        }
    }
    Ok(out.flush()?)
}
