//! Regression tests for observable effects of the on/off, solver and Asimov mutations.

use ricemath_phys_stats::asimov_discovery_z_unc;

/// Given a positive signal and finite uncertainty, discovery significance stays positive
/// when the background square underflows; the large-signal branch preserves this value.
#[test]
fn positive_signal_survives_underflowing_background_square() {
    let z = asimov_discovery_z_unc(0.25_f64, 1e-200, 1.0).unwrap();
    assert!(z.is_finite() && z > 0.0);
    let z = asimov_discovery_z_unc(0.25_f32, 1e-30, 1.0).unwrap();
    assert!(z.is_finite() && z > 0.0);
}
