//! Single-series application of the frozen conditional rule. No database or model required.
use anyhow::{ensure, Result};
use solventiq_cli::{potential, predict};
fn main() -> Result<()> {
    let args = std::env::args()
        .skip(1)
        .map(|s| s.parse::<f64>())
        .collect::<Result<Vec<_>, _>>()?;
    ensure!(
        args.len() == 5,
        "usage: estimate COLD_K MIDDLE_K MIDDLE_X HOT_K HOT_X"
    );
    let (c, m, xm, h, xh) = (args[0], args[1], args[2], args[3], args[4]);
    ensure!(
        h - c >= 20. && m - c >= 5. && h - m >= 5.,
        "outside P1 temperature-spacing criteria"
    );
    let y = predict(c, (m, xm), (h, xh))?;
    let x = 10f64.powf(y);
    let r = potential(x, xh).ok_or_else(|| anyhow::anyhow!("unphysical prediction, abstaining"))?;
    println!(
        "{}",
        serde_json::json!({"cold_mole_fraction":x,"cold_log10_x":y,"signed_equilibrium_fraction":r,"assumptions":"Measured saturation in identical solvent and solid phase. Fixed solvent inventory, no phase transition or loss. Negative denotes extra capacity. Does not predict yield or safety."})
    );
    Ok(())
}
