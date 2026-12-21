use serde_json::json;
use solventiq_workbench::*;
use std::{fs, path::PathBuf, sync::Arc};
fn dir() -> PathBuf {
    let p = std::env::temp_dir().join(format!("wb-{}", store::stamp()));
    fs::create_dir(&p).unwrap();
    p
}
fn table(name: &str, data: &str) -> anyhow::Result<Table> {
    Table::read(Arc::new(FileData::new(name.to_owned(), data.as_bytes())?))
}
fn fixture(s: &str) -> Project {
    let mut p = Project::demo();
    p.sources[0] = table("test.csv", s).unwrap().source;
    p
}
const CSV: &str = include_str!("../example/measurements.csv");
#[test]
fn frozen_equivalence() {
    let mut p = Project::demo();
    p.config =
        serde_json::from_str(include_str!("../../experiments/phase_3/demo/config.json")).unwrap();
    p.sources[0] = table(
        "demo.csv",
        include_str!("../../experiments/phase_3/demo/measurements.csv"),
    )
    .unwrap()
    .source;
    let a = analyze(&p).unwrap();
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("../../experiments/phase_3/demo/expected.json")).unwrap();
    assert_eq!(a.core["candidates"], expected["candidates"]);
}
#[test]
fn evidence_gates_and_conversions() {
    let a = analyze(&Project::demo()).unwrap();
    assert_eq!(a.rows.len(), 22);
    assert_eq!(a.rows[0].k, Some(280.));
    let x = a.rows[6].x.unwrap();
    assert!((x - 150. * 58.08 / (151160. + 150. * 58.08)).abs() < 1e-14);
    assert!(a.cases[0].pareto);
    assert!(!a.cases[1].pareto);
    assert_eq!(a.cases[0].rows.len(), 6);
    assert_eq!(a.cases[0].points.len(), 5);
    assert_eq!(a.cases[2].class, "EXTRAPOLATED");
    for c in &a.cases[2..7] {
        assert!(c.base().is_none())
    }
    assert!(a.issues.iter().any(|x| x.message.contains("CONFLICT")));
    assert_eq!(a.cases[0].fits.len(), 2);
    assert!((segment(0.01, 0.04, 0.5) - 0.02).abs() < 1e-14);
    for fit in &a.cases[0].fits {
        assert!(fit.residuals.iter().sum::<f64>().abs() < 1e-12)
    }
}
#[test]
fn invalid_rows_never_create_balances() {
    for bad in [
        ",0,K,0.05,x,",
        ",320,K,-1,x,",
        ",320,K,1,x,",
        ",320,F,0.05,x,",
        ",320,K,0.05,g/L,",
        ",320,K,NaN,x,",
    ] {
        let a = analyze(&fixture(&CSV.replacen(",320,K,0.05,x,", bad, 1))).unwrap();
        assert!(a.cases[0].base().is_none())
    }
    for (s, t) in [
        (",alpha,", ",beta,"),
        (",gravimetry,", ",,"),
        (",simulated", ",predicted"),
        (",0.0006,", ",-0.1,"),
    ] {
        assert!(analyze(&fixture(&CSV.replacen(s, t, 1))).unwrap().cases[0]
            .base()
            .is_none())
    }
    for bad in [
        CSV.replacen(",A,O,", ",Z,O,", 1),
        CSV.replacen("r1,", "r2,", 1),
    ] {
        assert!(analyze(&fixture(&bad)).is_err())
    }
}
#[test]
fn restrictions() {
    for (k, v) in [
        ("allowed", json!(false)),
        ("smiles", json!("bad[")),
        ("g_mol", json!(99.)),
        ("evidence", json!(null)),
    ] {
        let mut p = Project::demo();
        p.config["candidates"][0][k] = v;
        assert!(analyze(&p).unwrap().cases[0].base().is_none());
    }
    let mut p = Project::demo();
    p.config["candidates"][0]["evidence"]["equilibrium"] = json!(false);
    assert!(analyze(&p).unwrap().cases[0].base().is_none());
    p.config["loading"] = json!(1.1);
    assert!(analyze(&p).is_err())
}
#[test]
fn mapping() {
    let mut t = table("r.csv", &CSV.replacen("temperature,", "temp,", 1)).unwrap();
    assert!(t.records().is_err());
    t.source.mapping[7] = Some(7);
    assert_eq!(t.records().unwrap().len(), 22);
    t.source.mapping[7] = Some(1);
    assert!(t.records().is_err());
    assert!(table("r.csv", "a,A\nx,y").is_err());
    assert!(table("r.json", "[{}]").is_err());
    assert!(table("r.xlsx", "bad").is_err());
    let t = table("r.json", r#"[{"temperature":280,"unit":"x"}]"#).unwrap();
    assert_eq!(t.data[0][0], "280");
    assert!(FileData::new("file".into(), &vec![0; LIMIT + 1]).is_err())
}
#[test]
fn mass_property() {
    for feed in [1e-5, 1., 10., 10000.] {
        for loading in [0.1, 0.25, 0.75, 1.] {
            let mut p = Project::demo();
            p.feed_mol = feed;
            p.config["loading"] = json!(loading);
            p.inventory_kg = Some(1e-10);
            let a = analyze(&p).unwrap();
            for m in a.cases.iter().flat_map(|c| &c.scenarios) {
                assert!(((m.crystal_mol + m.dissolved_mol) / feed - 1.).abs() <= 1e-13);
                assert!(!m.within);
                assert_eq!(m.crystal_mol == 0., m.gross.is_none())
            }
        }
    }
}
#[test]
fn snapshots() {
    let d = dir();
    let p = Project::demo();
    let a = Arc::new(analyze(&p).unwrap());
    let file = store::save(&d, &p, Some(a.clone()), "backup").unwrap();
    let q = store::open(&file).unwrap();
    assert_eq!(analyze(&q).unwrap().core, a.core);
    assert!(q.parent.is_some());
    let mut b = fs::read(&file).unwrap();
    b[30] ^= 1;
    assert!(store::publish(&file, &b).is_err());
    store::publish(&d.join("broken.siq"), &b).unwrap();
    assert!(store::open(&d.join("broken.siq")).is_err());
    fs::write(d.join("future.part"), &b[..20]).unwrap();
    assert_eq!(store::revisions(&d).unwrap().len(), 2);
    assert_eq!(store::open(&file).unwrap().compound, p.compound);
    let mut b = store::encode(&p, None, "test".into()).unwrap();
    b.truncate(b.len() - 64);
    let i = b
        .windows(VERSION.len())
        .position(|x| x == VERSION.as_bytes())
        .unwrap();
    b[i + VERSION.len() - 1] = b'2';
    b.extend_from_slice(hash(&b).as_bytes());
    fs::write(d.join("future.siq"), b).unwrap();
    assert!(store::open(&d.join("future.siq")).is_err());
}
#[cfg(unix)]
#[test]
fn links() {
    let d = dir();
    let path = d.join("target");
    fs::write(&path, "keep").unwrap();
    let link = d.join("alias");
    std::os::unix::fs::symlink(&path, &link).unwrap();
    assert!(store::import(&link).is_err());
    assert!(store::publish(&link, b"bad").is_err());
    assert_eq!(fs::read(path).unwrap(), b"keep")
}
#[test]
fn export_replay() {
    let d = dir();
    let p = Project::demo();
    let a = analyze(&p).unwrap();
    let t = report::export(&d, &p, &a).unwrap();
    let pdf = fs::read_to_string(d.join(format!("{t}.pdf"))).unwrap();
    assert!(pdf.contains("80.81%") && pdf.contains("SIMULATED") && pdf.contains("CONFLICT"));
    let j: serde_json::Value =
        serde_json::from_slice(&fs::read(d.join(format!("{t}.json"))).unwrap()).unwrap();
    assert_eq!(j["analysis"]["core"], a.core)
}
#[test]
fn coverage_limit() {
    let mut data = CSV.lines().next().unwrap().to_owned();
    for i in 0..MAX_ROWS {
        data.push_str(&format!("\nu{i},CC(=O)Nc1ccc(O)cc1,A,O,alpha,SIM01,gravimetry,280,K,0.01,x,=,demo,1,0.001,prep,method,simulated"))
    }
    assert_eq!(analyze(&fixture(&data)).unwrap().rows.len(), MAX_ROWS);
    data.push_str(&format!("\n{}", CSV.lines().nth(1).unwrap()));
    assert!(table("many.csv", &data).is_err())
}
#[test]
fn prevent_hidden_origin_and_duplicate_json() {
    assert!(table("bad.json", r#"[{"x":1,"x":2}]"#).is_err());
    let mut p = Project::demo();
    p.sources[0].mapping[20] = None;
    assert!(analyze(&p).is_err());
    p = Project::demo();
    p.synthetic = false;
    assert!(analyze(&p)
        .unwrap()
        .cases
        .iter()
        .all(|c| c.base().is_none()));
}

#[test]
fn profiles_roundtrip_reject_and_rollback() {
    let mut p = Project::demo();
    let initial = analyze(&p).unwrap();
    let old = endpoint(&initial.core["candidates"][1]["cold"]).unwrap();
    let d = dir();
    for profile in registry::profiles() {
        p.config["curve"] = json!(profile.id);
        let a = analyze(&p).unwrap();
        let actual = endpoint(&a.core["candidates"][1]["cold"]).unwrap();
        let w = if profile.id == registry::Curve::Kelvin {
            0.5
        } else {
            (1. / 280. - 1. / 270.) / (1. / 290. - 1. / 270.)
        };
        let expected = 0.005 * 2.6f64.powf(w);
        assert!((actual - expected).abs() < 1e-14);
        assert_eq!(a.cases[1].base().unwrap().cold_x, actual);
        assert!(a.cases[2].base().is_none());
        assert_eq!(
            a.cases[0].base().unwrap().recovery,
            initial.cases[0].base().unwrap().recovery
        );
        let snap = store::save(&d, &p, Some(Arc::new(a.clone())), "review").unwrap();
        assert_eq!(analyze(&store::open(&snap).unwrap()).unwrap().core, a.core);
        let path = report::export(&d, &p, &a).unwrap();
        let data: serde_json::Value =
            serde_json::from_slice(&fs::read(d.join(format!("{path}.json"))).unwrap()).unwrap();
        assert_eq!(data["model"]["id"], json!(profile.id));
        let pdf = fs::read_to_string(d.join(format!("{path}.pdf"))).unwrap();
        let (expected, other) = match profile.id {
            registry::Curve::Kelvin => ("K", "1/K"),
            registry::Curve::Reciprocal => ("1/K", "K"),
        };
        assert!(pdf.contains(&format!(
            "Local interpolation uses log10 x linear in {expected}."
        )));
        assert!(!pdf.contains(&format!(
            "Local interpolation uses log10 x linear in {other}."
        )));
        assert!(pdf.contains(&format!("x {actual:.7}")));
        assert!(pdf.contains("Maximum charge within bounds 3.496381 kg"));
    }
    p.config["curve"] = json!("local-logx/9");
    assert!(analyze(&p).is_err() && p.structural().is_err());
    p.config["curve"] = json!("local-logx/1");
    assert_eq!(
        endpoint(&analyze(&p).unwrap().core["candidates"][1]["cold"]),
        Some(old)
    );
}
#[test]
fn joint_inventory_is_distinct_from_point_feasibility() {
    let mut p = Project::demo();
    p.inventory_kg = Some(3.45);
    let a = analyze(&p).unwrap();
    let c = &a.cases[0];
    assert!(c.base().unwrap().within);
    assert_eq!(c.inventory_robust, Some(false));
    assert!((c.maximum_charge_kg.unwrap() - 10. * 18.015 * 0.951 / 49.).abs() < 1e-12);
    assert!(!c.tasks.is_empty());
    assert_eq!(a.cases[1].inventory_robust, None);
    assert!(analyze_with_progress(&p, |n| n < 10).is_err());
}
#[test]
fn report_escaping() {
    let mut p = Project::demo();
    p.notes = "A (B) \\é\n".into();
    let pdf = String::from_utf8(report::pdf(&p, &analyze(&p).unwrap(), "date")).unwrap();
    assert!(pdf.contains(r"A \(B\) \\\\u{e9}\\u{a}"));
}
