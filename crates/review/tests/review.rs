use serde_json::{json, Value};
use solventiq_review::analyze;
use std::process::Command;
const CONFIG: &str = include_str!("../../../experiments/phase_3/demo/config.json");
const DATA: &str = include_str!("../../../experiments/phase_3/demo/measurements.csv");
fn config() -> Value {
    serde_json::from_str(CONFIG).unwrap()
}
fn result(c: &Value, d: &str) -> Value {
    analyze(&c.to_string(), d).unwrap()["candidates"].clone()
}
#[test]
fn classes_and_balance() {
    let a = result(&config(), DATA);
    for (r, label) in a.as_array().unwrap().iter().zip([
        "MEASURED",
        "INTERPOLATED",
        "EXTRAPOLATED",
        "INSUFFICIENT EVIDENCE",
        "EXCLUDED BY USER RESTRICTION",
        "UNRESOLVED SCIENTIFIC ASSUMPTION",
        "INVALID SCIENTIFIC INPUT",
    ]) {
        assert_eq!(r["class"], label, "{r}")
    }
    assert_eq!(a[6]["diagnostics"][0]["code"], "CONFLICT");
    assert!((a[0]["equilibrium"]["recovery"].as_f64().unwrap() - 80. / 99.).abs() < 1e-14);
    assert!(a[0]["uncertainty"]["recovery"].is_array());
    assert!(a[2]["equilibrium"].is_null());
    assert_eq!(a[2]["next_measurement"]["k"], 280.);
    assert_eq!(a[3]["hot"]["class"], "MEASURED");
    assert!(
        (a[3]["hot"]["x"].as_f64().unwrap() - 150. * 58.08 / (151160. + 150. * 58.08)).abs()
            < 1e-15
    );
}
#[test]
fn malformed() {
    assert!(analyze(CONFIG, &DATA.replace("qualifier", "wrong")).is_err());
    assert!(analyze(CONFIG, &DATA.replace("r2,", "r1,")).is_err());
    assert!(analyze(CONFIG, &DATA.replace(",A,", ",Z,")).is_err());
    let mut c = config();
    c["override"] = json!(true);
    assert!(analyze(&c.to_string(), DATA).is_err());
    for (x, y) in [
        ("0.01", "NaN"),
        ("0.01", "1.0"),
        ("0.01", "-1"),
        ("degC", "F"),
        ("0.01,x", "0.01,mol/L"),
        ("0.01,x,=", "0.01,x,<"),
        ("SIM01", ""),
        (",A,O", ",A,CO"),
        ("gravimetry", ""),
        ("alpha", "beta"),
    ] {
        assert_eq!(
            result(&config(), &DATA.replace(x, y))[0]["class"],
            "INVALID SCIENTIFIC INPUT"
        );
    }
}
#[test]
fn reject_alias_and_bounds() {
    let mut c = config();
    c["candidates"][1]["smiles"] = json!("OCC");
    c["candidates"][2]["smiles"] = json!("CCO");
    let r = result(&c, DATA);
    assert_eq!(r[1]["class"], "INVALID SCIENTIFIC INPUT");
    for (field, v) in [
        ("g_mol", json!(0)),
        ("smiles", json!("C.C")),
        ("smiles", json!("CC(=O)Nc1ccc(O)cc1")),
    ] {
        let mut c = config();
        c["candidates"][0][field] = v;
        assert_eq!(result(&c, DATA)[0]["class"], "INVALID SCIENTIFIC INPUT");
    }
    let mut c = config();
    c["candidates"][0]["bounds"]["cold_x"] = json!([0.02, 0.03]);
    assert_eq!(result(&c, DATA)[0]["class"], "INVALID SCIENTIFIC INPUT");
    let mut c = config();
    c["candidates"][0]["bounds"]["max_log10_width"] = json!(0.01);
    assert_eq!(
        result(&c, DATA)[0]["uncertainty"]["class"],
        "INSUFFICIENT EVIDENCE"
    );
}
#[test]
fn restrictions_precede_review() {
    for k in [
        "identity",
        "site",
        "single_liquid",
        "unchanged_unsolvated_solid",
        "safety",
        "environmental",
        "compatibility",
        "equilibrium",
    ] {
        let mut c = config();
        c["candidates"][0]["evidence"][k] = json!(false);
        assert!(result(&c, DATA)[0]["equilibrium"].is_null());
    }
}
#[test]
fn duplicates_and_reproducibility() {
    let d = format!("{DATA}r10,CC(=O)Nc1ccc(O)cc1,A,O,alpha,SIM01,gravimetry,280,K,0.01,x,=\n");
    assert_eq!(
        result(&config(), &d)[0]["diagnostics"][0]["code"],
        "DUPLICATE"
    );
    let r = analyze(CONFIG, DATA).unwrap();
    assert_eq!(
        r,
        analyze(
            r["original_config"].as_str().unwrap(),
            r["original_csv"].as_str().unwrap()
        )
        .unwrap()
    );
}
#[test]
fn monotone_interpolation() {
    for k in 281..320 {
        let mut c = config();
        c["cold_k"] = json!(k);
        c["candidates"][0]["bounds"] = Value::Null;
        let r = result(&c, DATA);
        let y = r[0]["cold"]["linear_T_x"].as_f64().unwrap();
        let expected = 0.01 * 5f64.powf((k - 280) as f64 / 40.);
        assert!((y - expected).abs() < 1e-14);
    }
}
#[test]
fn binary_refuses_overwrite() {
    let dir = std::env::temp_dir().join(format!("solventiq-review-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("result.json");
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_solventiq-review"))
            .args([
                "../../experiments/phase_3/demo/config.json",
                "../../experiments/phase_3/demo/measurements.csv",
            ])
            .arg(&path)
            .output()
            .unwrap()
    };
    let first = run();
    assert!(first.status.success() && first.stderr.is_empty());
    assert!(!run().status.success());
    let v: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(v, analyze(CONFIG, DATA).unwrap());
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn optional_console_summary() {
    let dir = std::env::temp_dir().join(format!("solventiq-table-{}", std::process::id()));
    let result = Command::new(env!("CARGO_BIN_EXE_solventiq-review"))
        .args([
            "../../experiments/phase_3/demo/config.json",
            "../../experiments/phase_3/demo/measurements.csv",
        ])
        .arg(&dir)
        .arg("--table")
        .output()
        .unwrap();
    assert!(result.status.success());
    let s = String::from_utf8(result.stdout).unwrap();
    assert!(s.contains("80.81%") && s.contains("CONFLICT") && s.contains("confirm 280 K"));
    assert!(!s.contains("SIM01"));
    std::fs::remove_file(dir).unwrap();
}
