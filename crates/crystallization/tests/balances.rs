use solventiq_crystallization::*;
fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 1e-12 * b.abs().max(1.),
        "got {a}, expected {b}"
    );
}
#[test]
fn analytical_balance() {
    // Initial 1 mol in 3 mol solvent, final capacity 1/3 mol.
    let b = cooling(0.25, 0.1, 1., 1.).unwrap();
    close(b.recovery, 2. / 3.);
    close(b.primary_mol, 3.);
    close(b.crystal_mol, 2. / 3.);
    close(b.solvent_per_product(20., 100.).unwrap().unwrap(), 0.9);
    close(
        cooling_heat_j(100., 20., b.crystal_mol, 3000.).unwrap(),
        4000.,
    );
    let unsat = cooling(0.25, 0.1, 1., 0.25).unwrap();
    close(unsat.recovery, 0.);
    close(unsat.signed_potential, -1. / 3.);
    assert_eq!(unsat.solvent_per_product(20., 100.).unwrap(), None);
}
#[test]
fn composition_and_dilution() {
    let f = primary_mole_fraction(0.25, 20., 60.).unwrap();
    close(f, 0.5);
    let b = antisolvent(0.25, 0.1, 1., 1., f).unwrap();
    close(b.recovery, 1. / 3.);
    close(b.added_mol, 3.);
    close(
        b.mixture_solvent_per_product(20., 60., 100.)
            .unwrap()
            .unwrap(),
        7.2,
    );
    assert!(b.solvent_per_product(20., 100.).is_err());
    assert_eq!(antisolvent(0.25, 0.2, 1., 1., f).unwrap().crystal_mol, 0.);
}
#[test]
fn conserve() {
    for a in [1e-20, 0.01, 0.3, 0.99, 1. - f64::EPSILON] {
        for b in [1e-20, 0.01, 0.9] {
            for f in [0.01, 0.2, 1.] {
                let r = antisolvent(a, b, 15., 0.9, f).unwrap();
                close(r.final_dissolved_mol + r.crystal_mol, 15.);
                close(r.primary_mol / (r.primary_mol + r.added_mol), f);
                assert!((0.0..=1.0).contains(&r.recovery));
            }
        }
    }
}
#[test]
fn curve_and_bounds() {
    let x = |k: f64| (-2000. / k).exp();
    let curve = [(270., x(270.)), (315., x(315.)), (330., x(330.))];
    close(interpolate(&curve, 300.).unwrap(), x(300.));
    assert_eq!(interpolate(&curve, 315.).unwrap(), x(315.));
    assert!(interpolate(&curve, 350.).is_err());
    assert!(interpolate(&[curve[0], curve[0]], 270.).is_err());
    let (lo, hi) = recovery_bounds(0.25, 0.1, 1., 2f64.log10()).unwrap();
    close(lo, -0.75);
    close(hi, 18. / 19.);
}
#[test]
fn reject() {
    for x in [0., -1., 1., 1.1, f64::NAN, f64::INFINITY] {
        assert!(cooling(x, 0.1, 1., 1.).is_err());
        assert!(cooling(0.1, x, 1., 1.).is_err());
    }
    assert!(cooling(0.8, 0.2, 1., 1.01).is_err());
    assert!(cooling(0.1, 0.5, f64::MAX, 1.).is_err());
    assert!(antisolvent(0.3, 0.2, 1., 0.5, 0.).is_err());
    assert!(primary_mole_fraction(0.2, 20., 0.).is_err());
    assert!(recovery_bounds(0.5, 0.1, 1., 1.).is_err());
    assert!(cooling_heat_j(100., 1., 1., -10.).is_err());
}
