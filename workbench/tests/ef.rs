use solventiq_workbench::*;
use std::{fs, sync::Arc};
fn fixture() -> Project {
    let mut p = Project::demo();
    p.study = study::Study::demo();
    confirm(&mut p);
    p
}
fn confirm(p: &mut Project) {
    p.study.confirmation = Some(p.study.context(p));
}
#[test]
fn profiles_fail_closed() {
    for m in registry::profiles() {
        let mut b = registry::portable(m.id).unwrap();
        assert_eq!(registry::import(&b).unwrap(), m.id);
        b[12] ^= 1;
        assert!(registry::import(&b).is_err());
    }
    assert!(registry::import(b"{}").is_err());
    assert!(registry::import(&[0; 16385]).is_err());
}
#[test]
fn context_and_constraints() {
    let mut p = fixture();
    p.config["candidates"][0]["allowed"] = false.into();
    assert!(analyze(&p).is_err());
    confirm(&mut p);
    assert!(analyze(&p).is_err());
    for s in [
        "0,0.04\n1,0.05",
        "0,0.04\n0.5,0.03\n0.5,0.04\n1,0.05",
        "0,0.05\n0.5,0.07\n1,0.04",
        "0,0.04\n0.5,NaN\n1,0.05",
        "0,0.04,0.01,0.02\n0.5,0.08,0.06,0.09\n1,0.05,0.04,0.06",
    ] {
        let mut p = fixture();
        p.study.values = s.into();
        confirm(&mut p);
        assert!(analyze(&p).is_err());
    }
    let mut p = fixture();
    p.study.melting = "319".into();
    confirm(&mut p);
    assert!(analyze(&p).is_err());
    let mut p = fixture();
    p.study.basis = "volume".into();
    confirm(&mut p);
    assert!(analyze(&p).is_err());
}
#[test]
fn interpolation_symmetry_and_ideal() {
    let mut p = fixture();
    let a = analyze(&p).unwrap().study.unwrap();
    let ideal = a.ideal.unwrap();
    for (i, t) in [280., 320.].iter().enumerate() {
        let ln = -26000. / 8.31446261815324 * (1. / t - 1. / 443.);
        assert!((ideal[i].ln() - ln).abs() < 1e-12);
    }
    assert_eq!(a.grid[25].x, 0.057);
    assert!(
        (a.grid[10].x.log10() - (0.04f64.log10() * 0.6 + 0.057f64.log10() * 0.4)).abs() < 1e-13
    );
    std::mem::swap(&mut p.study.a, &mut p.study.b);
    p.study.values = "0,0.05\n0.25,0.061\n0.5,0.066\n0.75,0.057\n1,0.04".into();
    confirm(&mut p);
    let b = analyze(&p).unwrap().study.unwrap();
    for (x, y) in a.grid.iter().zip(b.grid.iter().rev()) {
        let [lo, hi] = x.bounds.unwrap();
        assert!(lo <= x.x && x.x <= hi);
        assert!((x.x - y.x).abs() < 1e-14);
    }
}
#[test]
fn backup_and_stale_export() {
    let mut p = fixture();
    let a = Arc::new(analyze(&p).unwrap());
    let d = std::env::temp_dir().join(format!("ef-{}", store::stamp()));
    fs::create_dir(&d).unwrap();
    let b = store::save(&d, &p, Some(a.clone()), "backup").unwrap();
    let q = store::open(&b).unwrap();
    let r = analyze(&q).unwrap();
    assert_eq!(
        serde_json::to_value(&*a).unwrap(),
        serde_json::to_value(&r).unwrap()
    );
    let s = report::export(&d, &q, &r).unwrap();
    assert!(fs::read_to_string(d.join(format!("{s}.pdf")))
        .unwrap()
        .contains("ideal x"));
    p.feed_mol *= 2.;
    assert!(report::export(&d, &p, &a).is_err());
    p.feed_mol /= 2.;
    p.sources[0].mapping.swap(2, 4);
    assert!(report::export(&d, &p, &a).is_err());
}
#[test]
fn point_and_box() {
    let mut p = Project::demo();
    for (limit, status) in [(20., "Within box"), (3.45, "At risk")] {
        p.inventory_kg = Some(limit);
        let a = analyze(&p).unwrap();
        assert_eq!(
            a.cases[0].joint_status(&a.core["candidates"][0], &p.config),
            status
        );
        assert_eq!(
            a.cases[1].joint_status(&a.core["candidates"][1], &p.config),
            "Unresolved"
        );
    }
}
