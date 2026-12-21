use anyhow::{ensure, Context, Result};
use std::{fs, io::Write};
fn main() -> Result<()> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    ensure!(
        args.len() == 3 || (args.len() == 4 && args[3] == "--table"),
        "usage: solventiq-review CONFIG.json MEASUREMENTS.csv NEW_REPORT.json [--table]"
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
    if args.len() == 4 {
        println!("Equilibrium comparison in input order. Gross charge in kg/kg product.");
        println!(
            "{:<8} {:<37} {:>10} {:>10}   Notes",
            "ID", "Evidence", "Recovery", "Gross"
        );
        for row in report["candidates"].as_array().context("report schema")? {
            let e = &row["equilibrium"];
            let recovery = e["recovery"]
                .as_f64()
                .map_or("-".into(), |x| format!("{:.2}%", 100. * x));
            let gross = e["gross_kg_kg"]
                .as_f64()
                .map_or("-".into(), |x| format!("{x:.3}"));
            let mut notes = Vec::new();
            if let Some(s) = row["reason"].as_str() {
                notes.push(s.to_string());
            }
            if let Some(k) = row["next_measurement"]["k"].as_f64() {
                notes.push(format!("confirm {k} K"));
            }
            if e["point_floor_met"] == false {
                notes.push("below floor".to_owned());
            }
            if e["point_gross_within_limit"] == false {
                notes.push("over inventory limit".to_owned());
            }
            if let Some(s) = row["uncertainty"]["reason"].as_str() {
                notes.push(format!("abstain ({s})"));
            }
            if row["uncertainty"].is_string() {
                notes.push("no joint interval".to_owned());
            }
            if row["uncertainty"]["recovery"].is_array() {
                notes.push("user bounds only".to_owned());
            }
            for entry in row["diagnostics"].as_array().into_iter().flatten() {
                if let Some(s) = entry["code"].as_str() {
                    notes.push(s.to_string());
                }
            }
            println!(
                "{:<8} {:<37} {:>10} {:>10}   {}",
                row["id"].as_str().unwrap_or("?"),
                row["class"].as_str().unwrap_or("?"),
                recovery,
                gross,
                notes.join(", ")
            );
        }
    }
    println!("Review written. Read all diagnostic codes. No automatic selections.");
    Ok(())
}
