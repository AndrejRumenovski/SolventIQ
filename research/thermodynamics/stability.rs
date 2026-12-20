//! Analytical counterexample to using SLE residual convergence as a phase certificate.
//! Build and run from the repository root as described in thermodynamic_equations.md.
const R: f64 = 8.314_462_618_153_24;
const H: f64 = 25_000.0; // assumed J/mol, not a measured solid
const TM: f64 = 325.0; // K
const CHI: f64 = 3.0; // dimensionless, evaluated at a single T
const X: f64 = 0.60;
fn log_activity(x: f64) -> f64 {
    assert!(x > 0. && x <= 1.);
    x.ln() + CHI * (1. - x).powi(2)
}
fn mixing(x: f64) -> f64 {
    assert!(x > 0. && x < 1.);
    x * x.ln() + (1. - x) * (-x).ln_1p() + CHI * x * (1. - x)
}
fn main() {
    let t = (TM.recip() - R * log_activity(X) / H).recip();
    assert!(t > 0. && t < TM);
    let residual = |x: f64| log_activity(x) + H / R * (1. / t - 1. / TM);
    let second = 1. / (X * (1. - X)) - 2. * CHI;
    let slope = (X / (1. - X)).ln() + CHI * (1. - 2. * X);
    let step = 1e-4;
    let fd = (mixing(X + step) - 2. * mixing(X) + mixing(X - step)) / step.powi(2);
    assert!((second - fd).abs() < 1e-6);
    assert!(residual(X).abs() < 1e-12 && second < 0.);
    for (a, b) in [(0.01, 0.2), (0.5, 0.7), (0.8, 1.0)] {
        assert!(residual(a) * residual(b) < 0.);
    }
    let tpd = |w: f64| mixing(w) - mixing(X) - (w - X) * slope;
    assert!(tpd(0.05) < 0. && tpd(0.95) < 0.);
    assert!((tpd(X)).abs() < 1e-14);
    println!("T_K,x,ln_activity,ln_solid_activity,residual,curvature_at_x0,trial_tpd_from_x0");
    for x in [0.01, 0.05, 0.2, 0.5, X, 0.7, 0.8, 0.95, 1.0] {
        let trial = if x < 1. {
            tpd(x).to_string()
        } else {
            String::new()
        };
        println!(
            "{t},{x},{},{},{},{second},{trial}",
            log_activity(x),
            -H / R * (1. / t - 1. / TM),
            residual(x)
        );
    }
}
