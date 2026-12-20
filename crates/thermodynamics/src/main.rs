//! Reconcile publisher arithmetic separately from experimental prediction errors.
use anyhow::{ensure, Result};
use serde_json::json;
use solventiq_thermodynamics::*;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
const PREFIX: &str = "data/raw/22648301/BigSolDBv2.2";
const OUT: &str = "research/thermodynamics/engine";
fn fusion(tm: f64, h_kj: f64) -> Result<Fusion> {
    Ok(Fusion {
        heat: JoulePerMol::new(h_kj * 1000.)?,
        melting: Kelvin::new(tm)?,
        delta_cp: DeltaCpJPerMolK::new(0.)?,
    })
}
#[derive(Default)]
struct Metrics {
    errors: Vec<f64>,
    papers: Map<String, (usize, f64)>,
    solutes: Set<String>,
    systems: Set<(String, String)>,
}
impl Metrics {
    fn add(&mut self, r: &csv::StringRecord, e: f64) {
        self.errors.push(e);
        let item = self.papers.entry(r[12].to_string()).or_default();
        item.0 += 1;
        item.1 += e.abs();
        self.solutes.insert(r[0].to_string());
        self.systems.insert((r[0].to_string(), r[3].to_string()));
    }
    fn save(&self, w: &mut csv::Writer<std::fs::File>, group: &str) -> Result<()> {
        let mut abs: Vec<_> = self.errors.iter().map(|x| x.abs()).collect();
        abs.sort_by(f64::total_cmp);
        let n = abs.len();
        ensure!(n > 0);
        let per_paper: Vec<_> = self.papers.values().map(|(i, e)| e / *i as f64).collect();
        w.serialize((
            group,
            n,
            self.papers.len(),
            self.solutes.len(),
            self.systems.len(),
            abs.iter().sum::<f64>() / n as f64,
            (abs.iter().map(|x| x * x).sum::<f64>() / n as f64).sqrt(),
            (abs[n / 2] + abs[(n - 1) / 2]) / 2.,
            self.errors.iter().sum::<f64>() / n as f64,
            per_paper.iter().sum::<f64>() / per_paper.len() as f64,
            per_paper.iter().copied().fold(0., f64::max),
        ))?;
        Ok(())
    }
}
fn main() -> Result<()> {
    let mut n = 0;
    let (mut ideal, mut gamma, mut g_file, mut rounded) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
    let mut trunc = 0.0_f64;
    for row in csv::Reader::from_path(format!("{PREFIX}_gamma.csv"))?.records() {
        let r = row?;
        let at = |i: usize| r[i].parse::<f64>();
        let t = Kelvin::new(at(6)?)?;
        let s = fusion(at(8)?, at(10)?)?;
        let ln = s.ln_activity(t)?;
        let x = MoleFraction::new(at(7)?)?;
        let derived = -s.residual(t, x, &Ideal)?;
        let target = at(13)?.ln();
        for v in [target, derived, at(15)?, at(14)?.ln()] {
            ensure!(v.is_finite());
        }
        ideal = ideal.max((ln - target).abs());
        gamma = gamma.max((derived - at(15)?).abs());
        rounded = rounded.max((ln * R / 8.314 - target).abs());
        trunc = trunc.max((ln * R / 8.314_462_618 - target).abs());
        g_file = g_file.max((at(14)?.ln() - at(15)?).abs());
        n += 1;
    }
    let mut forms = Map::new();
    for row in csv::Reader::from_path(format!("{PREFIX}_solid_forms.csv"))?.records() {
        let r = row?;
        if &r[11] != "DSC" || &r[14] != "DSC" {
            continue;
        }
        let key = (
            r[0].trim().to_lowercase(),
            r[2].to_string(),
            r[3].to_string(),
        );
        let s = fusion(r[10].parse()?, r[13].parse()?)?;
        forms
            .entry(key)
            .and_modify(|s| *s = None)
            .or_insert(Some(s));
    }
    let mut mask = Map::new();
    for row in
        csv::Reader::from_path("research/quality/admissible_benchmark_datasets/pure.csv")?.records()
    {
        let r = row?;
        mask.insert(r[0].parse::<usize>()?, r[1].parse::<u8>()?);
    }
    let mut all = Metrics::default();
    let mut test = Metrics::default();
    let mut pred = csv::Writer::from_path(format!("{OUT}/numerical_tests/sle_measurements.csv"))?;
    pred.write_record([
        "ordinal",
        "joint_fold",
        "ideal_log10_x",
        "log10_prediction_minus_observation",
    ])?;
    let mut over = 0;
    for (j, row) in csv::Reader::from_path(format!("{PREFIX}.csv"))?
        .records()
        .enumerate()
    {
        let Some(fold) = mask.get(&(j + 1)) else {
            continue;
        };
        let r = row?;
        let Some(Some(s)) = forms.get(&(
            r[12].trim().to_lowercase(),
            r[0].to_string(),
            r[13].to_string(),
        )) else {
            continue;
        };
        let t = Kelvin::new(r[1].parse()?)?;
        if t.value() >= s.melting.value() {
            over += 1;
            continue;
        }
        let y = s.ln_activity(t)? / std::f64::consts::LN_10;
        let e = y - MoleFraction::new(r[4].parse()?)?.value().log10();
        all.add(&r, e);
        if *fold == 0 {
            test.add(&r, e);
        }
        pred.serialize((j + 1, *fold, y, e))?;
    }
    pred.flush()?;
    let summary = json!({"n_derived":n,"max_abs_diff_ln_x_ideal":ideal,"max_abs_diff_ln_gamma":gamma,"max_internal_ln_gamma_diff":g_file,"max_abs_diff_ln_x_using_R_8_314":rounded,"max_abs_diff_ln_x_using_R_8_314462618":trunc,"qa_mask_count":mask.len(),"dsc_at_or_above_tm":over});
    std::fs::write(
        format!("{OUT}/reconciliation.json"),
        serde_json::to_string_pretty(&summary)?,
    )?;
    println!("{summary:#}");
    let mut w = csv::Writer::from_path(format!("{OUT}/thermodynamic_benchmarks.csv"))?;
    w.write_record([
        "domain",
        "n",
        "dois",
        "solutes",
        "systems",
        "mae_log10_x",
        "rmse",
        "median_abs",
        "bias",
        "macro_paper_mae",
        "worst_paper_mae",
    ])?;
    all.save(&mut w, "A08_mask_DSC_all")?;
    test.save(&mut w, "A08_mask_DSC_joint_fold0")?;
    w.flush()?;
    Ok(())
}
