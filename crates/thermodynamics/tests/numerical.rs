use solventiq_thermodynamics::*;
fn k(v: f64) -> Kelvin {
    Kelvin::new(v).unwrap()
}
fn x(v: f64) -> MoleFraction {
    MoleFraction::new(v).unwrap()
}
fn fusion(cp: f64) -> Fusion {
    Fusion {
        melting: k(400.),
        heat: JoulePerMol::new(23000.).unwrap(),
        delta_cp: DeltaCpJPerMolK::new(cp).unwrap(),
    }
}
fn nrtl() -> Nrtl {
    Nrtl {
        b12_k: -121.2691 * 4.184 / R,
        b21_k: 1337.8574 * 4.184 / R,
        alpha: 0.2974,
    }
}
#[test]
fn independent_reference() {
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../research/thermodynamics/engine/numerical_tests/independent.csv"
    );
    let mut max_delta = 0.0_f64;
    let mut count = 0;
    for row in csv::Reader::from_path(file).unwrap().records() {
        let r = row.unwrap();
        let num = |i: usize| r[i].parse::<f64>().unwrap();
        let s = Fusion {
            melting: k(num(2)),
            heat: JoulePerMol::new(num(3)).unwrap(),
            delta_cp: DeltaCpJPerMolK::new(num(4)).unwrap(),
        };
        let t = k(num(1));
        let bounds = [x(1e-40), x(1.)];
        let result = match &r[0] {
            "nrtl" => s.solve(t, &nrtl(), bounds, 150).unwrap(),
            "fixed" => s
                .solve(t, &FixedGamma::new(num(5)).unwrap(), bounds, 150)
                .unwrap(),
            "ideal" => s.ideal_x(t).unwrap(),
            _ => panic!("unknown method"),
        };
        let delta = (result.value().ln() - num(6).ln()).abs();
        assert!(delta <= 1e-10, "{delta:e} at {r:?}");
        max_delta = max_delta.max(delta);
        count += 1;
    }
    assert_eq!(count, 37);
    println!("Reference max abs ln x difference {max_delta:e}");
}
#[test]
fn published_liquid_reference() {
    let m = nrtl();
    let t = k(343.15);
    let g1 = m.ln_gamma(t, x(0.252)).unwrap().exp();
    let m2 = Nrtl {
        b12_k: m.b21_k,
        b21_k: m.b12_k,
        ..m
    };
    let g2 = m2.ln_gamma(t, x(0.748)).unwrap().exp();
    assert!((g1 - 1.936051651447544).abs() < 1e-12);
    assert!((g2 - 1.1536630452052914).abs() < 1e-12);
    let d = |model: Nrtl, z: f64| {
        (model.ln_gamma(t, x(z + 1e-6)).unwrap() - model.ln_gamma(t, x(z - 1e-6)).unwrap()) / 2e-6
    };
    assert!((0.252 * d(m, 0.252) - 0.748 * d(m2, 0.748)).abs() < 1e-9);
}
#[test]
fn melting_and_ideal_limits() {
    for cp in [-25., 0., 50.] {
        let s = fusion(cp);
        assert_eq!(s.ideal_x(k(400.)).unwrap(), x(1.));
        let a = s.ideal_x(k(320.)).unwrap();
        assert!(a.value() > s.ideal_x(k(300.)).unwrap().value());
        assert!(
            (s.solve(k(320.), &Ideal, [x(1e-100), x(1.)], 128)
                .unwrap()
                .value()
                - a.value())
            .abs()
                < 1e-12
        );
        assert!(s.ln_activity(k(400. - 1e-10)).unwrap() < 0.);
    }
    let y = fusion(0.).ln_activity(k(320.)).unwrap();
    assert!((y + 23000. / R * (1. / 320. - 1. / 400.)).abs() < 1e-14);
}
#[test]
fn domain_checks() {
    for z in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(Kelvin::new(z).is_err());
        assert!(JoulePerMol::new(z).is_err());
        assert!(FixedGamma::new(z).is_err());
        assert!(MoleFraction::new(z).is_err());
    }
    assert!(MoleFraction::new(1.1).is_err());
    assert!(DeltaCpJPerMolK::new(f64::NAN).is_err());
    assert_eq!(fusion(0.).ideal_x(k(401.)), Err(Failure::AboveMeltingPoint));
    assert_eq!(
        fusion(300.).ideal_x(k(300.)),
        Err(Failure::OutsideFusionDomain)
    );
    assert_eq!(fusion(0.).ideal_x(k(0.01)), Err(Failure::Unphysical));
    assert!(fusion(0.).ln_activity(k(0.01)).unwrap().is_finite());
    assert!(Nrtl {
        b12_k: -1e308,
        ..nrtl()
    }
    .ln_gamma(k(300.), x(0.5))
    .is_err());
}
#[test]
fn errors_propagate() {
    let s = fusion(0.);
    assert_eq!(
        s.solve(k(300.), &Ideal, [x(0.9), x(1.)], 128),
        Err(Failure::NoBracket)
    );
    assert_eq!(
        s.solve(k(300.), &nrtl(), [x(1e-20), x(1.)], 1),
        Err(Failure::NoConvergence)
    );
    assert!(s.solve(k(300.), &Ideal, [x(1.), x(0.9)], 128).is_err());
    assert!(s.solve(k(300.), &Ideal, [x(0.01), x(0.9)], 0).is_err());
}

#[test]
fn fixed_temperature_curvature_and_equivalence() {
    for t in [k(275.), k(310.), k(355.)] {
        let model = nrtl();
        let fast = model.prepare(t).unwrap();
        for i in 1..100 {
            let a = i as f64 / 100.;
            assert_eq!(model.ln_gamma(t, x(a)), fast.ln_gamma(t, x(a)));
            // binary Gibbs-Duhem gives g'' = (1/x + d ln gamma_1/dx)/(1-x).
            let h = 1e-6;
            let at = |u| model.ln_gamma(t, x(u)).unwrap();
            let check = (a.recip() + (at(a + h) - at(a - h)) / (2. * h)) / (1. - a);
            assert!((check - fast.curvature(x(a)).unwrap()).abs() < 2e-7);
        }
        assert_eq!(
            fast.ln_gamma(k(322.), x(0.3)),
            Err(Failure::InvalidUnitsOrValue)
        );
        assert!(fast.curvature(x(1.)).is_err());
    }
    // Symmetric regular-solution counterexample in the alpha=0 limit.
    let m = Nrtl {
        b12_k: 450.,
        b21_k: 450.,
        alpha: 0.,
    }
    .prepare(k(300.))
    .unwrap();
    assert!(m.curvature(x(0.6)).unwrap() < 0.);
}
