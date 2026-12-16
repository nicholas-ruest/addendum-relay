//! Split-conformal finite-sample adjustment for declared synthetic populations.
use thiserror::Error;
/// Calibration failure.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum CalibrationError {
    /// At least eight finite scores and alpha in (0,1) are required.
    #[error("insufficient or invalid calibration scores")]
    Invalid,
}
/// Upper split-conformal quantile using the finite-sample rank.
pub fn upper_quantile(scores: &[f64], alpha: f64) -> Result<f64, CalibrationError> {
    if scores.len() < 8
        || !(0.0..1.0).contains(&alpha)
        || scores
            .iter()
            .any(|x| !x.is_finite() || !(0.0..=1.0).contains(x))
    {
        return Err(CalibrationError::Invalid);
    }
    let mut sorted = scores.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = (((sorted.len() + 1) as f64 * (1.0 - alpha)).ceil() as usize)
        .saturating_sub(1)
        .min(sorted.len() - 1);
    Ok(sorted[rank])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rank_is_finite_sample_correct() {
        let s = [
            0.01, 0.02, 0.03, 0.04, 0.05, 0.06, 0.07, 0.08, 0.09, 0.10, 0.11, 0.12,
        ];
        assert_eq!(upper_quantile(&s, 0.2).unwrap(), 0.11)
    }
}
