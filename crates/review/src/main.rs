use anyhow::{ensure, Context, Result};
use std::{fs, io::Write};
fn main() -> Result<()> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    ensure!(
        args.len() == 3,
        "usage: solventiq-review CONFIG.json MEASUREMENTS.csv NEW_REPORT.json"
    );
    let report = solventiq_review::analyze(
        &fs::read_to_string(&args[0]).context("configuration read failed")?,
        &fs::read_to_string(&args[1]).context("measurement read failed")?,
    )?;
    let bytes = serde_json::to_vec_pretty(&report)?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&args[2])
        .context("new private report required")?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    println!("Review written. Read all diagnostic codes. No automatic selections.");
    Ok(())
}
