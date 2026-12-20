//! Distribution-free split calibration for exchangeable groups.
pub fn upper(scores: &[f64], coverage: f64) -> Result<f64, &'static str> {
    if !(coverage > 0. && coverage <= 1.) || scores.iter().any(|s| !s.is_finite() || *s < 0.) {
        return Err("invalid calibration input");
    }
    let k = ((scores.len() + 1) as f64 * coverage).ceil() as usize;
    if k > scores.len() {
        return Err("insufficient independent groups for finite radius");
    }
    let mut v = scores.to_vec();
    v.sort_by(f64::total_cmp);
    Ok(v[k - 1])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finite_rank() {
        assert_eq!(upper(&[4., 2., 1., 3.], 0.6), Ok(3.));
        assert!(upper(&[1.; 8], 0.9).is_err());
        assert!(upper(&[1.; 9], 0.9).is_ok());
        assert!(upper(&[f64::NAN], 0.5).is_err());
        assert!(upper(&[], 0.5).is_err());
    }
}
