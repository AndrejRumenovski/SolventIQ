use std::io::Write;
fn main() -> anyhow::Result<()> {
    let mut out = std::fs::File::create("data/processed/phase_2/words.bin")?;
    let mut desc = std::collections::BTreeMap::new();
    let start = std::time::Instant::now();
    for r in csv::Reader::from_path("research/identity/independent_reference.csv")?.records() {
        let r = r?;
        if let Ok(m) = solventiq_chemistry::features(&r[0]) {
            desc.insert(r[0].to_string(), m.clone());
            for word in m.fingerprint {
                out.write_all(&word.to_le_bytes())?;
            }
        }
    }
    std::fs::write(
        "data/processed/phase_2/features.json",
        serde_json::to_vec(&desc)?,
    )?;
    eprintln!("feature seconds {}", start.elapsed().as_secs_f64());
    Ok(())
}
