use std::io::Write;
fn main() -> anyhow::Result<()> {
    let mut out = std::fs::File::create("data/processed/phase_2/words.bin")?;
    let start = std::time::Instant::now();
    for r in csv::Reader::from_path("research/identity/independent_reference.csv")?.records() {
        if let Ok(m) = solventiq_chemistry::features(&r?[0]) {
            for word in m.fingerprint {
                out.write_all(&word.to_le_bytes())?;
            }
        }
    }
    eprintln!("feature seconds {}", start.elapsed().as_secs_f64());
    Ok(())
}
