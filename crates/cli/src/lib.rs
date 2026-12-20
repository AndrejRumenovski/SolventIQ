//! Conditional equilibrium screening from two measured solubilities.
//! No extrapolation is safe in the presence of an unobserved phase change.
use anyhow::{ensure, Result};
/// Predict log10 mole fraction at cold K. (middle K, x), (hot K, x).
pub fn predict(cold: f64, mid: (f64, f64), hot: (f64, f64)) -> Result<f64> {
    let ((m, xm), (h, xh)) = (mid, hot);
    ensure!(
        cold > 0. && cold < m && m < h && h.is_finite() && xm > 0. && xm < 1. && xh > 0. && xh < 1.,
        "invalid anchors"
    );
    let y = xm.log10() + (xh.log10() - xm.log10()) * ((m - cold) / cold) * (h / (m - h));
    ensure!(y.is_finite(), "unstable extrapolation");
    Ok(y)
}
pub fn potential(cold: f64, hot: f64) -> Option<f64> {
    if !(cold > 0. && cold < 1. && hot > 0. && hot < 1.) {
        return None;
    }
    let r = 1. - (cold / (1. - cold)) / (hot / (1. - hot));
    r.is_finite().then_some(r)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known() {
        let y = |k: f64| 10_f64.powf(1. - 900. / k);
        assert!(
            (predict(280., (300., y(300.)), (320., y(320.))).unwrap() - y(280.).log10()).abs()
                < 1e-12
        );
        assert!((potential(0.1, 0.25).unwrap() - 2. / 3.).abs() < 1e-14);
        assert!(potential(0.25, 0.1).unwrap() < 0.);
    }
    #[test]
    fn invalid() {
        assert!(predict(0., (300., 0.2), (320., 0.1)).is_err());
        assert!(predict(290., (320., 0.2), (320., 0.1)).is_err());
        assert!(potential(1., 0.5).is_none());
        assert!(potential(f64::NAN, 0.5).is_none());
    }
}
