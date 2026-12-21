//! Offline comparison of measured single-solvent curves. No prediction
//! weights or site approvals are distributed with this workflow.
pub mod condition;
pub mod registry;
use anyhow::{ensure, Context, Result};
use registry::Curve;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use solventiq_chemistry::{candidate, features};
use solventiq_crystallization::cooling;
use solventiq_optimization::{
    envelope::{Assessment, Case},
    Eligibility,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    #[serde(default)]
    curve: Curve,
    schema: String,
    solute: String,
    solute_g_mol: f64,
    form: String,
    batch: String,
    method: String,
    cold_k: f64,
    hot_k: f64,
    loading: f64,
    floor: f64,
    max_gross_kg_kg: f64,
    candidates: Vec<Solvent>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Solvent {
    id: String,
    smiles: String,
    g_mol: f64,
    allowed: bool,
    evidence: Option<Evidence>,
    bounds: Option<Envelope>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    record: String,
    identity: bool,
    unchanged_unsolvated_solid: bool,
    equilibrium: bool,
    single_liquid: bool,
    safety: bool,
    environmental: bool,
    compatibility: bool,
    site: bool,
    window_k: [f64; 2],
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    record: String,
    cold_x: [f64; 2],
    hot_x: [f64; 2],
    max_log10_width: f64,
}
#[derive(Clone, Copy)]
struct Kelvin(f64);
#[derive(Clone, Copy)]
struct MoleFraction(f64);
#[derive(Clone, Copy)]
struct Point {
    t: Kelvin,
    x: MoleFraction,
    row: usize,
}
const INVALID: &str = "INVALID SCIENTIFIC INPUT";
const UNKNOWN: &str = "UNRESOLVED SCIENTIFIC ASSUMPTION";
const SHORT: &str = "INSUFFICIENT EVIDENCE";
const EXCLUDED: &str = "EXCLUDED BY USER RESTRICTION";
const MEASURED: &str = "MEASURED";
const INTERP: &str = "INTERPOLATED";
const EXTRA: &str = "EXTRAPOLATED";
const HEADER: [&str; 12] = [
    "source_id",
    "solute",
    "solvent_id",
    "solvent",
    "form",
    "batch",
    "method",
    "temperature",
    "temperature_unit",
    "value",
    "unit",
    "qualifier",
];
fn text(s: &str) -> bool {
    !s.trim().is_empty()
        && s.trim() == s
        && !s.chars().any(char::is_control)
        && !matches!(
            s.to_ascii_lowercase().as_str(),
            "unknown" | "na" | "n/a" | "-" | "none" | "null"
        )
}
fn valid_x(x: f64) -> bool {
    x > 0. && x < 1.
}
fn material(s: &str, mw: f64) -> bool {
    !s.contains('.')
        && mw > 0.
        && mw.is_finite()
        && features(s)
            .is_ok_and(|f| f.descriptors[7] == 0. && (f.descriptors[0] / mw - 1.).abs() <= 0.005)
}
fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn parse(r: &csv::StringRecord, n: usize, c: &Config, s: &Solvent) -> Result<Point> {
    ensure!(text(&r[0]), "MISSING_SOURCE");
    ensure!(r[1] == c.solute && r[3] == s.smiles, "IDENTITY_MISMATCH");
    ensure!(r[4] == c.form && r[5] == c.batch, "FORM_OR_BATCH");
    ensure!(r[6] == c.method, "METHOD");
    ensure!(&r[11] == "=", "CENSORED_OR_UNKNOWN");
    let num = |i: usize| r[i].parse::<f64>().context("NOT_NUMERIC");
    let t = num(7)?
        + match &r[8] {
            "K" => 0.,
            "degC" => 273.15,
            _ => anyhow::bail!("TEMPERATURE_UNIT"),
        };
    ensure!(t.is_finite() && t > 0., "TEMPERATURE_DOMAIN");
    let v = num(9)?;
    let x = match &r[10] {
        "x" => v,
        "g/kg_solvent" => {
            let q = v * s.g_mol / (1000. * c.solute_g_mol);
            ensure!(q > 0. && q.is_finite(), "MASS_RATIO");
            q / (1. + q)
        }
        _ => anyhow::bail!("CONCENTRATION_UNIT"),
    };
    ensure!(valid_x(x), "CONCENTRATION_DOMAIN");
    Ok(Point {
        t: Kelvin(t),
        x: MoleFraction(x),
        row: n,
    })
}
fn at(v: &[Point], k: f64, curve: Curve) -> Result<(&'static str, Option<f64>, Value)> {
    if let Some(p) = v.iter().find(|p| (p.t.0 - k).abs() <= 1e-8) {
        return Ok((
            MEASURED,
            Some(p.x.0),
            json!({"class":MEASURED,"x":p.x.0,"k":k,"rows":[p.row]}),
        ));
    }
    if v.len() < 2 {
        return Ok((SHORT, None, json!({"k":k,"class":SHORT})));
    }
    let i = v.partition_point(|p| p.t.0 < k).clamp(1, v.len() - 1);
    let (a, b) = (v[i - 1], v[i]);
    let (lo, hi) = (a.t.0, b.t.0);
    let kind = if lo < k && k < hi { INTERP } else { EXTRA };
    let y = a.x.0.log10();
    let dy = (b.x.0.log10() - y) * (k - lo) / (hi - lo);
    let direct = 10f64.powf(y + dy);
    let inverse = 10f64.powf(y + dy * hi / k);
    ensure!(valid_x(direct) && valid_x(inverse), "CURVE_OUT_OF_DOMAIN");
    Ok((
        kind,
        Some(if curve == Curve::Kelvin {
            direct
        } else {
            inverse
        }),
        json!({"class":kind,"k":k,"rows":[a.row,b.row],"linear_T_x":direct,"linear_inverse_T_x":inverse,"spread_log10":(direct.log10()-inverse.log10()).abs(),"spread_is_interval":false}),
    ))
}
fn review(
    c: &Config,
    s: &Solvent,
    records: &[(usize, csv::StringRecord)],
    alias: bool,
) -> Result<Value> {
    let mut notes = vec![];
    let stop = |class: &str, why: &str, notes: &[Value]| json!({"id":s.id,"class":class,"reason":why,"diagnostics":notes});
    let mut v = vec![];
    for (n, r) in records {
        match parse(r, *n, c, s) {
            Ok(p) => v.push(p),
            Err(e) => notes.push(json!({"row":n,"code":e.to_string()})),
        }
    }
    let mut invalid = !notes.is_empty();
    v.sort_by(|a, b| a.t.0.total_cmp(&b.t.0));
    for w in v.windows(2) {
        if (w[0].t.0 - w[1].t.0).abs() <= 2e-8 {
            let conflict = w[0].x.0 != w[1].x.0;
            notes.push(
                json!({"rows":[w[0].row,w[1].row],"code":if conflict{"CONFLICT"}else{"DUPLICATE"}}),
            );
            invalid |= conflict;
        }
    }
    v.dedup_by(|a, b| (a.t.0 - b.t.0).abs() <= 2e-8);
    if !material(&s.smiles, s.g_mol) || alias {
        notes.push(json!({"code":"IDENTITY_ALIAS_OR_MASS"}));
        invalid = true;
    }
    if !s.allowed {
        return Ok(stop(EXCLUDED, "NOT_PERMITTED", &notes));
    }
    if invalid {
        return Ok(stop(INVALID, "REVIEW_SOURCE", &notes));
    }
    let Some(e) = &s.evidence else {
        return Ok(stop(UNKNOWN, "MISSING_EVIDENCE", &notes));
    };
    if !e.site || !e.environmental || !e.compatibility || !e.safety {
        return Ok(stop(EXCLUDED, "SITE_RESTRICTION", &notes));
    }
    if !(e.identity
        && e.unchanged_unsolvated_solid
        && e.single_liquid
        && e.equilibrium
        && text(&e.record))
    {
        return Ok(stop(UNKNOWN, "PHASE_IDENTITY_OR_EQUILIBRIUM", &notes));
    }
    let [lo, hi] = e.window_k;
    let eligibility = Eligibility {
        safety: Some(e.safety),
        compatibility: Some(e.compatibility),
        environmental: Some(e.environmental),
        site: Some(e.site),
        kelvin: Some((lo, hi)),
    };
    if !(lo > 0. && lo < hi) {
        return Ok(stop(INVALID, "WINDOW", &notes));
    }
    if !eligibility.permits(c.cold_k, c.hot_k) {
        return Ok(stop(EXCLUDED, "SITE_WINDOW", &notes));
    }
    if v.iter().any(|p| p.t.0 < lo || p.t.0 > hi) {
        return Ok(stop(UNKNOWN, "ANCHOR_OUTSIDE_WINDOW", &notes));
    }
    let (ck, cold, mut cd) = at(&v, c.cold_k, c.curve)?;
    let (hk, hot, mut hd) = at(&v, c.hot_k, c.curve)?;
    if c.curve == Curve::Reciprocal {
        for item in [&mut hd, &mut cd] {
            if let Some(x) = item["linear_inverse_T_x"].as_f64() {
                item["selected_x"] = json!(x)
            }
        }
    }
    let class = [SHORT, EXTRA, INTERP, MEASURED]
        .into_iter()
        .find(|&x| x == ck || x == hk)
        .unwrap();
    let mut report = json!({"id":s.id,"class":class,"cold":cd,"hot":hd,"diagnostics":notes,"uncertainty":"No validated joint interval","decision":"Scientist review only"});
    if class != MEASURED {
        report["next_measurement"] = json!({"k":if hk!=MEASURED{c.hot_k}else{c.cold_k},"why":"Missing measured endpoint. Confirm before interpreting the balance."});
    }
    if matches!(class, SHORT | EXTRA) {
        return Ok(report);
    }
    let (hot, cold) = (hot.unwrap(), cold.unwrap());
    let bal = cooling(hot, cold, 1., c.loading)?;
    let gross = bal.solvent_per_product(s.g_mol, c.solute_g_mol)?;
    ensure!(
        gross.is_none_or(|v| v.is_finite() && v > 0.),
        "NUMERICAL_RANGE"
    );
    report["equilibrium"] = json!({"recovery":bal.recovery,"gross_kg_kg":gross,"basis":if c.curve==Curve::Kelvin{"one mol initial solute, log x linear in K for interpolation"}else{"one mol initial solute, log x linear in reciprocal K for interpolation"},"point_floor_met":bal.recovery>=c.floor,"point_gross_within_limit":gross.map(|g|g<=c.max_gross_kg_kg)});
    if let Some(b) = &s.bounds {
        ensure!(
            text(&b.record) && b.max_log10_width > 0.,
            "INVALID_BOUND_RECORD"
        );
        for (x, [a, z]) in [(cold, b.cold_x), (hot, b.hot_x)] {
            ensure!(
                valid_x(a) && a <= x && x <= z && valid_x(z),
                "INVALID_BOUND"
            );
        }
        let width = |x: [f64; 2]| x[1].log10() - x[0].log10();
        if width(b.hot_x).max(width(b.cold_x)) > b.max_log10_width {
            report["uncertainty"] = json!({"class":SHORT,"reason":"EXCEEDS_APPROVED_WIDTH"});
            return Ok(report);
        }
        let case = Case {
            eligibility,
            cold_k: c.cold_k,
            hot_k: c.hot_k,
            phase_verified: Some(true),
            identity_verified: Some(true),
            equilibrium_verified: Some(true),
            in_domain: Some(true),
            hot_x: b.hot_x,
            cold_x: b.cold_x,
            loading: [c.loading; 2],
            solvent_g_mol: s.g_mol,
            solute_g_mol: c.solute_g_mol,
        };
        report["uncertainty"] = match case.assess(c.floor, c.max_gross_kg_kg)? {
            Assessment::Abstain(reason) => json!({"class":SHORT,"reason":format!("{reason:?}")}),
            Assessment::WithinLimits(r) => {
                json!({"source":"user joint bounds, coverage unverified","recovery":r.recovery,"max_gross_kg_kg":r.gross_kg_per_kg_product_max})
            }
        };
    }
    Ok(report)
}
/// Strict, self-contained local artifact. Treat it with the same confidentiality as the input.
pub fn analyze(config: &str, csv_text: &str) -> Result<Value> {
    let c: Config = serde_json::from_str(config)
        .map_err(|_| anyhow::anyhow!("invalid configuration schema"))?;
    ensure!(
        c.schema == "solventiq/review/1"
            && text(&c.form)
            && text(&c.batch)
            && text(&c.method)
            && !c.candidates.is_empty(),
        "invalid campaign metadata"
    );
    ensure!(
        material(&c.solute, c.solute_g_mol),
        "unsupported solute or molar mass"
    );
    ensure!(
        c.cold_k > 0.
            && c.hot_k - c.cold_k > 2e-8
            && c.loading > 0.
            && c.loading <= 1.
            && c.floor > 0.
            && c.floor <= 1.
            && c.max_gross_kg_kg > 0.,
        "invalid objective"
    );
    let mut groups = BTreeMap::new();
    let mut aliases = BTreeMap::new();
    let key = |s: &str| candidate(s).unwrap_or_default();
    let solute = key(&c.solute);
    ensure!(!solute.is_empty(), "unresolved solute");
    for s in &c.candidates {
        ensure!(
            text(&s.id) && groups.insert(s.id.as_str(), vec![]).is_none(),
            "invalid or duplicate solvent id"
        );
        *aliases.entry(key(&s.smiles)).or_insert(0) += 1;
    }
    let mut reader = csv::Reader::from_reader(csv_text.as_bytes());
    ensure!(reader.headers()?.iter().eq(HEADER), "invalid CSV header");
    let mut sources = BTreeSet::new();
    for (i, r) in reader.records().enumerate() {
        let r = r.map_err(|_| anyhow::anyhow!("invalid CSV record {}", i + 1))?;
        ensure!(
            sources.insert(r[0].to_string()),
            "repeated source id at record {}",
            i + 1
        );
        groups
            .get_mut(&r[2])
            .with_context(|| format!("undeclared candidate at record {}", i + 1))?
            .push((i + 1, r));
    }
    let reports = c
        .candidates
        .iter()
        .map(|s| {
            let k = key(&s.smiles);
            review(
                &c,
                s,
                &groups[s.id.as_str()],
                k.is_empty() || k == solute || aliases[&k] > 1,
            )
            .unwrap_or_else(|e| json!({"id":s.id,"class":INVALID,"reason":e.to_string()}))
        })
        .collect::<Vec<_>>();
    Ok(
        json!({"schema":"solventiq/report/1","engine":env!("CARGO_PKG_VERSION"),"curve":c.curve,"config_sha256":digest(config),"csv_sha256":digest(csv_text),"configuration":serde_json::from_str::<Value>(config)?,"original_config":config,"original_csv":csv_text,"candidates":reports,"scope":"Confidential review. Equilibrium only. No recommendation, isolated yield, process safety or phase certification."}),
    )
}
