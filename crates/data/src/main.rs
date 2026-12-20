use anyhow::{bail, Result};
use solventiq_data::{ingest, CHUNK_SIZE};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, source, out, bad] if cmd == "ingest" => {
            let (run, n) = ingest(source.as_ref(), out.as_ref(), bad.as_ref(), CHUNK_SIZE)?;
            eprintln!("{} chunks reused", n);
            println!("{}", serde_json::to_string_pretty(&run)?);
        }
        [cmd, archive] if cmd == "inspect" => {
            let mut w = csv::Writer::from_writer(std::io::stdout());
            solventiq_data::archives::inspect(archive.as_ref(), |entry| Ok(w.serialize(entry)?))?;
            w.flush()?;
        }
        [cmd, format] if cmd == "article" && (format == "xml" || format == "json") => {
            let a =
                solventiq_data::thermoml::Article::read(std::io::stdin().lock(), format == "xml")?;
            println!("{}", serde_json::to_string(&a)?);
        }
        _ => {
            bail!("ingest FILE PROCESSED QUARANTINE | inspect ARCHIVE | article xml|json < ARTICLE")
        }
    }
    Ok(())
}
