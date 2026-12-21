//! Scientific session shared by the native application and the batch interface.
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use solventiq_crystallization::cooling;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
pub mod input;
pub use solventiq_review::registry;
pub mod report;
pub mod store;
pub mod study;
pub use input::*;

pub fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
pub const VERSION: &str = "workbench/1";
pub const GOALS: [&str; 5] = [
    "Review constraints",
    "Higher hot x",
    "Higher recovery",
    "Lower gross demand",
    "Lower solvent cost",
];
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    #[serde(default, skip_serializing_if = "study::Study::empty")]
    pub study: study::Study,
    pub name: String,
    pub compound: String,
    pub description: String,
    pub notes: String,
    pub campaign: String,
    pub synthetic: bool,
    pub config: Value,
    pub names: BTreeMap<String, String>,
    pub prices: BTreeMap<String, f64>,
    pub feed_mol: f64,
    pub inventory_kg: Option<f64>,
    pub goal: String,
    pub sources: Vec<Source>,
    pub attachments: Vec<Arc<FileData>>,
    pub parent: Option<String>,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            name: "New campaign".into(),
            study: Default::default(),
            compound: String::new(),
            description: String::new(),
            notes: String::new(),
            campaign: String::new(),
            synthetic: false,
            config: json!({"schema":"solventiq/review/1","solute":"","solute_g_mol":0.,"form":"","method":"","batch":"","cold_k":280.,"hot_k":320.,"loading":1.,"floor":0.75,"max_gross_kg_kg":10.,"candidates":[]}),
            names: BTreeMap::new(),
            prices: BTreeMap::new(),
            feed_mol: 1.,
            inventory_kg: None,
            goal: GOALS[0].into(),
            sources: vec![],
            attachments: vec![],
            parent: None,
        }
    }
}
impl Project {
    pub fn demo() -> Self {
        let name_list = [
            "Water",
            "Ethanol",
            "Methanol",
            "Acetone",
            "1-Propanol",
            "1-Butanol",
            "Acetonitrile",
            "Ethyl acetate",
            "2-Propanol",
        ];
        let t = Table::read(Arc::new(
            FileData::new(
                "measurements.csv".into(),
                include_bytes!("../example/measurements.csv"),
            )
            .unwrap(),
        ))
        .unwrap();
        Self {
            name: "Cooling screen 01".into(),
            compound: "Paracetamol".into(),
            description: "Synthetic temperature series for review training only".into(),
            campaign: "Pilot bench  /  SIM01".into(),
            synthetic: true,
            config: serde_json::from_str(include_str!("../example/config.json")).unwrap(),
            names: name_list
                .iter()
                .enumerate()
                .map(|(i, &n)| (((65 + i as u8) as char).to_string(), n.to_owned()))
                .collect(),
            feed_mol: 10.,
            inventory_kg: Some(20.),
            sources: vec![t.source],
            ..Default::default()
        }
    }
    pub fn label(&self, id: &str) -> String {
        self.names
            .get(id)
            .filter(|x| !x.trim().is_empty())
            .map(|s| format!("{id}   {s}"))
            .unwrap_or_else(|| id.to_owned())
    }
    pub fn structural(&self) -> Result<()> {
        ensure!(
            self.study.values.len() <= 65536
                && self.config["solute"]
                    .as_str()
                    .is_some_and(|s| s.len() <= 512),
            "Invalid study or structure size"
        );
        registry::Curve::load(&self.config)?;
        ensure!(
            self.config["candidates"].is_array()
                && self.config["candidates"].as_array().unwrap().len() <= 128
                && self.sources.len() <= 64
                && self.attachments.len() <= 64,
            "Invalid project or exceeded file or candidate limit"
        );
        for s in self.config["candidates"].as_array().unwrap() {
            ensure!(s.is_object(), "Invalid candidate record");
            ensure!(
                s["smiles"].as_str().is_some_and(|s| s.len() <= 512),
                "Invalid solvent structure"
            );
            for (k, fields) in [
                ("evidence", vec!["window_k"]),
                ("bounds", vec!["hot_x", "cold_x"]),
            ] {
                let v = &s[k];
                ensure!(
                    v.is_null()
                        || (v.is_object()
                            && fields
                                .iter()
                                .all(|f| v[*f].as_array().is_some_and(|t| t.len() == 2))),
                    "Invalid restriction values"
                );
            }
        }
        ensure!(
            self.sources
                .iter()
                .map(|s| s.file.bytes64.len())
                .chain(self.attachments.iter().map(|s| s.bytes64.len()))
                .sum::<usize>()
                <= 32 * 1024 * 1024,
            "Total encoded sources and attachments exceed 32 MiB"
        );
        for a in &self.attachments {
            a.bytes()?;
        }
        Ok(())
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Issue {
    pub severity: String,
    pub id: String,
    pub message: String,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Reading {
    pub file: usize,
    pub line: usize,
    pub fields: Vec<String>,
    pub k: Option<f64>,
    pub x: Option<f64>,
    pub u: Option<f64>,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Fit {
    pub inverse: bool,
    pub intercept: f64,
    pub slope: f64,
    pub rmse: f64,
    pub residuals: Vec<f64>,
}
impl Fit {
    pub fn at(&self, k: f64) -> Option<f64> {
        let x = 10f64.powf(self.intercept + self.slope * if self.inverse { 1. / k } else { k });
        (x > 0. && x < 1.).then_some(x)
    }
    fn new(p: &[[f64; 2]], inverse: bool) -> Option<Self> {
        if p.len() < 2 {
            return None;
        }
        let n = p.len() as f64;
        let xs: Vec<_> = p
            .iter()
            .map(|[k, _]| if inverse { 1. / k } else { *k })
            .collect();
        let x = xs.iter().sum::<f64>() / n;
        let y = p.iter().map(|v| v[1].log10()).sum::<f64>() / n;
        let s = xs
            .iter()
            .zip(p)
            .map(|(t, a)| (t - x) * (a[1].log10() - y))
            .sum::<f64>()
            / xs.iter().map(|t| (t - x).powi(2)).sum::<f64>();
        let mut f = Self {
            inverse,
            intercept: y - s * x,
            slope: s,
            rmse: 0.,
            residuals: vec![],
        };
        for &[k, v] in p {
            f.residuals.push(v.log10() - f.at(k)?.log10())
        }
        f.rmse = (f.residuals.iter().map(|r| r * r).sum::<f64>() / n).sqrt();
        Some(f)
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Mass {
    pub loading: f64,
    pub hot_x: f64,
    pub cold_x: f64,
    pub crystal_mol: f64,
    pub dissolved_mol: f64,
    pub solvent_kg: f64,
    pub gross: Option<f64>,
    pub recovery: f64,
    pub cost: Option<f64>,
    pub within: bool,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Case {
    pub id: String,
    pub class: String,
    pub points: Vec<[f64; 2]>,
    pub fits: Vec<Fit>,
    pub rows: Vec<usize>,
    pub scenarios: Vec<Mass>,
    pub tasks: Vec<String>,
    pub pareto: bool,
    #[serde(default)]
    pub maximum_charge_kg: Option<f64>,
    #[serde(default)]
    pub inventory_robust: Option<bool>,
}
impl Case {
    pub fn joint_status(&self, core: &Value, config: &Value) -> &'static str {
        if self.class.starts_with("EXCLUDED") {
            return "Excluded";
        }
        if self.base().is_none() {
            return "No balance";
        }
        let u = &core["uncertainty"];
        let (Some(lo), Some(d), Some(f), Some(m)) = (
            u["recovery"][0].as_f64(),
            u["max_gross_kg_kg"].as_f64(),
            config["floor"].as_f64(),
            config["max_gross_kg_kg"].as_f64(),
        ) else {
            return "Unresolved";
        };
        if lo >= f && d <= m && self.inventory_robust != Some(false) {
            "Within box"
        } else {
            "At risk"
        }
    }
    pub fn base(&self) -> Option<&Mass> {
        self.scenarios.first()
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Analysis {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub study: Option<study::ResultSet>,
    #[serde(skip)]
    stamp: String,
    pub version: String,
    pub core: Value,
    pub rows: Vec<Reading>,
    pub cases: Vec<Case>,
    pub issues: Vec<Issue>,
}
fn num(v: &Value) -> Result<f64> {
    v.as_f64().context("Missing numeric configuration")
}
pub fn endpoint(v: &Value) -> Option<f64> {
    v["x"]
        .as_f64()
        .or(v["selected_x"].as_f64())
        .or(v["linear_T_x"].as_f64())
}
fn advice(code: &str) -> &'static str {
    match code {
        "CONFLICT" => "Resolve different results at the same temperature before fitting.",
        "DUPLICATE" => "Matching condition counted once. Check replicate IDs.",
        "FORM_OR_BATCH" => "Separate solid forms and batches.",
        "IDENTITY_MISMATCH" | "IDENTITY_ALIAS_OR_MASS" => {
            "Check exact SMILES, charge, synonyms and molar mass."
        }
        "NOT_PERMITTED" | "SITE_RESTRICTION" | "SITE_WINDOW" => {
            "Excluded. Respect the approved site window and restrictions."
        }
        "MISSING_EVIDENCE" | "PHASE_IDENTITY_OR_EQUILIBRIUM" => {
            "Document identity, form, equilibrium and phase evidence."
        }
        "TEMPERATURE_UNIT" | "TEMPERATURE_DOMAIN" => "Check positive kelvin or degC.",
        "CONCENTRATION_DOMAIN" | "CONCENTRATION_UNIT" | "MASS_RATIO" => {
            "Use 0 < x < 1 or positive g/kg solvent."
        }
        "METHOD" => "Separate protocols.",
        "CENSORED_OR_UNKNOWN" => "Only exact observations qualify.",
        _ => "Inspect source and approval records.",
    }
}
fn normalized(r: &[String], sm: f64, m: f64) -> Option<(f64, f64)> {
    let k = r[7].parse::<f64>().ok()?
        + match &*r[8] {
            "K" => 0.,
            "degC" => 273.15,
            _ => return None,
        };
    let v = r[9].parse::<f64>().ok()?;
    let x = match &*r[10] {
        "x" => v,
        "g/kg_solvent" if v > 0. => {
            let ratio = v * sm / (1000. * m);
            ratio / (1. + ratio)
        }
        _ => return None,
    };
    (k.is_finite() && k > 0. && x > 0. && x < 1.).then_some((k, x))
}
pub fn analyze(p: &Project) -> Result<Analysis> {
    analyze_with_progress(p, |_| true)
}
pub fn analyze_with_progress(
    p: &Project,
    mut progress: impl FnMut(usize) -> bool,
) -> Result<Analysis> {
    ensure!(progress(0), "Analysis cancelled");
    p.structural()?;
    ensure!(
        !p.name.trim().is_empty() && !p.compound.trim().is_empty() && !p.campaign.trim().is_empty(),
        "Enter project, compound and campaign"
    );
    ensure!(
        p.feed_mol > 0.
            && p.feed_mol.is_finite()
            && p.inventory_kg.is_none_or(|x| x > 0. && x.is_finite())
            && p.prices.values().all(|p| p.is_finite() && *p >= 0.)
            && GOALS.contains(&p.goal.as_str()),
        "Check feed, inventory, prices and objective"
    );
    let c = &p.config;
    let solvents = c["candidates"].as_array().unwrap();
    let m = num(&c["solute_g_mol"])?;
    let mut w = csv::Writer::from_writer(Vec::new());
    w.write_record(&FIELDS[..12])?;
    let mut rows = Vec::new();
    let mut issues = vec![];
    let mut failed = BTreeSet::new();
    let mut warn = |s: &str, id: &str, message: String| {
        issues.push(Issue {
            severity: s.into(),
            id: id.into(),
            message,
        })
    };
    for (fi, src) in p.sources.iter().enumerate() {
        let mut table = Table::read(src.file.clone())?;
        table.source.mapping.clone_from(&src.mapping);
        for (li, r) in table.records()?.into_iter().enumerate() {
            ensure!(rows.len() < MAX_ROWS, "Split campaigns above 20000 rows");
            if rows.len().is_multiple_of(256) {
                ensure!(progress(rows.len()), "Analysis cancelled");
            }
            let id = &r[2];
            let sm = solvents
                .iter()
                .find(|s| s["id"] == *id)
                .and_then(|s| s["g_mol"].as_f64())
                .unwrap_or(0.);
            let n = rows.len() + 1;
            if r[12].trim().is_empty() {
                warn(
                    "Review",
                    id,
                    format!("Row {n} lacks laboratory or publication provenance."),
                )
            }
            let u = r[14]
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && *x >= 0. && *x < 1.);
            let status = match r[20].as_str() {
                "" => true,
                "simulated" => p.synthetic,
                "measured" => !p.synthetic,
                _ => false,
            };
            if !status
                || (!r[14].is_empty() && u.is_none())
                || (!r[19].is_empty() && r[19] != "true")
                || [(17, m), (18, sm)].iter().any(|&(i, val)| {
                    !r[i].is_empty()
                        && !r[i]
                            .parse::<f64>()
                            .is_ok_and(|a| a > 0. && (a / val - 1.).abs() <= 0.005)
                })
            {
                failed.insert(id.clone());
                warn(
                    "Block",
                    id,
                    format!("Row {n} check origin, equilibrium, u_x and declared molar masses."),
                )
            }
            w.write_record(&r[..12])?;
            let z = normalized(&r, sm, m);
            rows.push(Reading {
                file: fi + 1,
                line: li + 1,
                k: z.map(|x| x.0),
                x: z.map(|x| x.1),
                u,
                fields: r,
            });
        }
    }
    ensure!(progress(rows.len()), "Analysis cancelled");
    let mut core = solventiq_review::analyze(&c.to_string(), &String::from_utf8(w.into_inner()?)?)?;
    let mut cases = vec![];
    for (s, v) in solvents
        .iter()
        .zip(core["candidates"].as_array_mut().unwrap())
    {
        ensure!(progress(rows.len()), "Analysis cancelled");
        let id = s["id"].as_str().unwrap().to_string();
        if failed.contains(&id) {
            *v = json!({"id":id,"class":"INVALID SCIENTIFIC INPUT","reason":"METADATA","diagnostics":v["diagnostics"]})
        }
        let class = v["class"].as_str().unwrap().to_string();
        let mut tasks = vec![];
        if v["diagnostics"]
            .as_array()
            .is_some_and(|d| d.iter().any(|m| m["code"] == "CONFLICT"))
            && !class.starts_with("EXCLUDED")
        {
            tasks.push(
                "Reconcile conflicting replicates against the lab record before using this curve."
                    .into(),
            )
        }
        for d in v["diagnostics"].as_array().unwrap() {
            let code = d["code"].as_str().unwrap_or("");
            warn(
                if code == "DUPLICATE" {
                    "Review"
                } else {
                    "Block"
                },
                &id,
                format!(
                    "{} {}   {}",
                    code,
                    d.get("row")
                        .or(d.get("rows"))
                        .map(Value::to_string)
                        .unwrap_or_default(),
                    advice(code)
                ),
            )
        }
        if let Some(reason) = v["reason"].as_str() {
            let msg = format!("{reason}   {}", advice(reason));
            warn(
                if class.starts_with("EXCLUDED") {
                    "Limit"
                } else {
                    "Block"
                },
                &id,
                msg.clone(),
            );
            if !class.starts_with("EXCLUDED") {
                tasks.push(msg)
            }
        }
        let indices: Vec<_> = rows
            .iter()
            .enumerate()
            .filter_map(|(i, r)| (r.fields[2] == id).then_some(i))
            .collect();
        let mut points = vec![];
        let mut scenarios = vec![];
        if v.get("cold").is_some() {
            for side in ["cold", "hot"] {
                if v[side]["class"] != "MEASURED" {
                    tasks.push(format!("Confirm {side} x at {} K to check the recovery floor and remove dependence on the curve.",v[side]["k"]))
                }
            }
            points = indices
                .iter()
                .map(|&i| [rows[i].k.unwrap(), rows[i].x.unwrap()])
                .collect();
            points.sort_by(|a, b| a[0].total_cmp(&b[0]));
            points.dedup_by(|a, b| (a[0] - b[0]).abs() <= 2e-8);
            if v.get("equilibrium").is_some() {
                let h = endpoint(&v["hot"]).unwrap();
                let l = endpoint(&v["cold"]).unwrap();
                let load = num(&c["loading"])?;
                let mw = num(&s["g_mol"])?;
                for (loading, hot_x, cold_x) in [
                    (load, h, l),
                    (load * 0.9, h, l),
                    (load, h * 0.99, l),
                    (load, h, l * 1.01),
                ] {
                    if cold_x >= 1. {
                        continue;
                    }
                    let b = cooling(hot_x, cold_x, p.feed_mol, loading)?;
                    let solvent_kg = b.primary_mol * mw / 1000.;
                    let gross = b.solvent_per_product(mw, m)?;
                    let cost = p.prices.get(&id).map(|price| price * solvent_kg);
                    ensure!(
                        solvent_kg.is_finite()
                            && solvent_kg > 0.
                            && cost.is_none_or(f64::is_finite),
                        "Unsupported numerical range"
                    );
                    let within = b.recovery >= num(&c["floor"])?
                        && gross.is_some_and(|x| x <= c["max_gross_kg_kg"].as_f64().unwrap())
                        && p.inventory_kg.is_none_or(|a| solvent_kg <= a);
                    scenarios.push(Mass {
                        loading,
                        hot_x,
                        cold_x,
                        crystal_mol: b.crystal_mol,
                        dissolved_mol: b.final_dissolved_mol,
                        solvent_kg,
                        gross,
                        recovery: b.recovery,
                        cost,
                        within,
                    });
                }
                if !v["uncertainty"]["recovery"].is_array() {
                    tasks.push("Obtain joint hot and cold bounds before judging sensitivity to assay error.".into())
                }
            }
        }
        let mut maximum_charge_kg = None;
        let mut inventory_robust = None;
        if v["uncertainty"]["recovery"].is_array() {
            let h = num(&s["bounds"]["hot_x"][0])?;
            let l = num(&s["bounds"]["cold_x"][1])?;
            let charge = cooling(h, l, p.feed_mol, num(&c["loading"])?)?.primary_mol
                * num(&s["g_mol"])?
                / 1000.;
            ensure!(
                charge.is_finite() && charge > 0.,
                "Unsupported charge bound"
            );
            maximum_charge_kg = Some(charge);
            inventory_robust = p.inventory_kg.map(|limit| charge <= limit);
            if inventory_robust == Some(false) {
                let msg=format!("Joint bounds allow {charge:.6} kg, exceeding inventory. Confirm the hot endpoint or review the approved inventory.");
                warn("Limit", &id, msg.clone());
                tasks.push(msg);
            }
        }
        let fits = [false, true]
            .into_iter()
            .filter_map(|b| Fit::new(&points, b))
            .collect();
        cases.push(Case {
            id,
            class,
            points,
            rows: indices,
            scenarios,
            tasks,
            fits,
            pareto: false,
            maximum_charge_kg,
            inventory_robust,
        });
    }
    let frontier: Vec<_> = cases
        .iter()
        .map(|a| {
            a.base().is_some_and(|b| {
                b.within
                    && !cases.iter().filter_map(Case::base).any(|x| {
                        x.within
                            && x.recovery >= b.recovery
                            && x.gross <= b.gross
                            && (x.recovery > b.recovery || x.gross < b.gross)
                    })
            })
        })
        .collect();
    for (a, flag) in cases.iter_mut().zip(frontier) {
        a.pareto = flag
    }
    Ok(Analysis {
        study: p.study.calculate(p, &cases)?,
        stamp: p.scientific_stamp()?,
        version: env!("CARGO_PKG_VERSION").into(),
        core,
        rows,
        cases,
        issues,
    })
}
pub fn segment(x: f64, y: f64, f: f64) -> f64 {
    (x.ln() * (1. - f) + y.ln() * f).exp()
}

impl Project {
    fn scientific_stamp(&self) -> Result<String> {
        // Notes can be edited after analysis. Bind everything else including mapping and source digests.
        Ok(hash(&serde_json::to_vec(&(
            &self.config,
            &self.study,
            &self.prices,
            self.feed_mol,
            self.inventory_kg,
            &self.campaign,
            &self.compound,
            self.synthetic,
            self.sources
                .iter()
                .map(|s| (&s.file.name, &s.file.sha256, &s.mapping))
                .collect::<Vec<_>>(),
        ))?))
    }
}
impl Analysis {
    pub fn validate_inputs(&self, p: &Project) -> Result<()> {
        ensure!(
            self.stamp == p.scientific_stamp()?,
            "Recalculate after input changes"
        );
        for s in &p.sources {
            s.file.bytes()?;
        }
        Ok(())
    }
}
