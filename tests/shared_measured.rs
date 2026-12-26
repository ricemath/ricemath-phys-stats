//! The shared `ricemath-core` measured value goes into a `_u` function with no conversion.

use num_core::Fraction;
use ricemath_phys_stats::uncertain::{Measured as LocalPath, UncertainError};

#[test]
fn shared_value_goes_into_u_function() {
    let shared: num_core::measured::Measured<f64> =
        num_core::measured::Measured::new(4.0, 0.5).expect("valid std_dev");
    let same: LocalPath<f64> = shared;
    let out = ricemath_phys_stats::asymptotic_u::p_value_from_q_u(same);
    assert!(out.is_ok());
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let third = Fraction::new(1, 3).expect("valid fraction");
    let m = ricemath_phys_stats::uncertain::Measured::<f64>::from_fraction(third)
        .expect("fraction fits");
    assert_eq!(m.std_dev().to_bits(), 0.0_f64.to_bits());
    assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
}

#[test]
fn shared_error_text_is_unchanged() {
    let shared = num_core::measured::Measured::new(1.0_f64, -1.0).unwrap_err();
    let local: UncertainError = shared.into();
    assert_eq!(local, UncertainError::BadStdDev { input: "" });
    assert_eq!(local.to_string(), "std_dev is negative, infinite or NaN");
}
