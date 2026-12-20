use solventiq_mixtures::*;
fn c(id: &str, fraction: f64, x: f64) -> Component<'_> {
    Component { id, fraction, x }
}
#[test]
fn exchange_and_endpoints() {
    for basis in [Basis::Mass, Basis::Mole] {
        for temperature in [true, false] {
            let model = Model {
                basis,
                temperature,
                beta: Features::repeat(0.031),
            };
            for i in 0..=1000 {
                let a = c("O", i as f64 / 1000., 0.005);
                let b = c("CCO", (1000 - i) as f64 / 1000., 0.05);
                let q = Query::new(basis, 307., a, b).unwrap();
                let r = Query::new(basis, 307., b, a).unwrap();
                assert_eq!(model.raw_log(&q).unwrap(), model.raw_log(&r).unwrap());
                assert_eq!(q.linear_x(), r.linear_x());
                if i == 0 || i == 1000 {
                    let x = if i == 0 { b.x } else { a.x };
                    assert_eq!(model.raw_log(&q).unwrap(), x.log10());
                    assert!((model.predict_x(&q).unwrap() - x).abs() < 1e-14);
                }
            }
        }
    }
}
#[test]
fn invalid_inputs() {
    for (a, b) in [
        (f64::NAN, 0.),
        (-0.1, 1.),
        (0., 0.),
        (0.4, 0.61),
        (1., 1e-9),
        (1.1, 0.),
    ] {
        assert!(normalize(a, b).is_err());
    }
    let (a, b) = normalize(0.6, 0.4000000001).unwrap();
    assert!((a + b - 1.).abs() < 1e-14);
    let a = c("CO", 0.5, 0.1);
    let b = c("O", 0.5, 0.01);
    for t in [0., -1., f64::INFINITY, f64::NAN] {
        assert!(Query::new(Basis::Mole, t, a, b).is_err());
    }
    for bad in [
        a,
        c("-", 0.5, 0.2),
        c("O", 0.5, 1.),
        c("O", 0.5, 0.),
        c("O", 0.5, f64::NAN),
    ] {
        assert!(Query::new(Basis::Mass, 300., a, bad).is_err());
    }
    assert!(Basis::parse("volume").is_err());
    let q = Query::new(Basis::Mass, 300., a, b).unwrap();
    let mut m = Model {
        basis: Basis::Mole,
        temperature: true,
        beta: Features::repeat(10.),
    };
    assert!(m.raw_log(&q).is_err());
    m.basis = Basis::Mass;
    assert!(m.predict_x(&q).is_err());
    m.beta = Features::repeat(f64::NAN);
    assert!(m.raw_log(&q).is_err());
}
#[test]
fn analytical_midpoint() {
    let q = Query::new(Basis::Mole, 298.15, c("O", 0.5, 1e-4), c("CO", 0.5, 1e-2)).unwrap();
    assert!((q.log_blend() + 3.).abs() < 1e-14);
    assert!((q.linear_x() - 0.00505f64.log10()).abs() < 1e-14);
    assert_eq!(
        q.features(true),
        Features::from_row_slice(&[1., 0., 2., 4., 0., 1., 0., 2.])
    );
}
