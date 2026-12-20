mod etl {
    pub mod fingerprint {
        pub const FP_WORDS: usize = 16;
        pub type Fingerprint = [u64; 16];
    }
}
#[allow(dead_code)]
#[path = "../../tmp/phase2/source/bitmako/src/search/tanimoto.rs"]
mod upstream;
fn exact<const N: usize>(a: &[u64; N], b: &[u64; N]) -> f64 {
    let mut n = 0;
    let mut d = 0;
    for (x, y) in a.iter().zip(b) {
        n += (x & y).count_ones();
        d += (x | y).count_ones();
    }
    n as f64 / d.max(1) as f64
}
fn scan<const N: usize>(
    v: &[[u64; N]],
    f: impl Fn(&[u64; N], &[u64; N]) -> f64,
) -> (Vec<usize>, f64) {
    let now = std::time::Instant::now();
    let best = v
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let (mut top, mut pos) = (-1., 0);
            for (j, b) in v.iter().enumerate() {
                if i != j {
                    let s = f(a, b);
                    if s > top {
                        top = s;
                        pos = j;
                    }
                }
            }
            pos
        })
        .collect::<Vec<_>>();
    (best, now.elapsed().as_secs_f64())
}
fn main() {
    let bytes = std::fs::read("data/processed/phase_2/words.bin").unwrap();
    let full: Vec<[u64; 32]> = bytes
        .chunks_exact(256)
        .map(|b| {
            std::array::from_fn(|i| u64::from_le_bytes(b[i * 8..i * 8 + 8].try_into().unwrap()))
        })
        .collect();
    let folded: Vec<[u64; 16]> = full
        .iter()
        .map(|b| std::array::from_fn(|i| b[i] | b[i + 16]))
        .collect();
    let original = |a: &[u64; 16], b: &[u64; 16]| upstream::tanimoto(a, b) as f64;
    let mut max: f64 = 0.;
    for a in &folded {
        for b in &folded {
            max = max.max((exact(a, b) - original(a, b)).abs());
        }
    }
    let (a, t) = scan(&full, exact);
    let (b, u) = scan(&folded, exact);
    let (c, w) = scan(&folded, original);
    assert!(max < 1e-7);
    println!("structures,pairs,max_abs_error,top_changes_same_bits,top_changes_folding,full_s,folded_s,bitmako_s");
    println!(
        "{},{},{max},{},{},{t},{u},{w}",
        a.len(),
        a.len() * (a.len() - 1),
        b.iter().zip(&c).filter(|(x, y)| x != y).count(),
        a.iter().zip(&b).filter(|(x, y)| x != y).count()
    );
}
