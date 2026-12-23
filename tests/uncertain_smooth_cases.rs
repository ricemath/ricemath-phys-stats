//! Error and warning cases of the seam-free functions that the Go tests mirror.

use ricemath_phys_stats::lee::sidak_p_global_u;
use ricemath_phys_stats::normal::normal_sf_u;
use ricemath_phys_stats::uncertain::{Measured, UncertainError};

#[test]
fn nan_z_is_a_plain_error() {
    let r = normal_sf_u(Measured::exact(f64::NAN));
    assert!(matches!(r, Err(UncertainError::Plain(_))));
}

#[test]
fn sidak_warns_near_each_limit() {
    let a = sidak_p_global_u(
        Measured::new(0.01_f64, 0.01).unwrap(),
        Measured::exact(10.0),
    )
    .unwrap();
    assert_eq!(a.warning.unwrap().input, "p_local");
    let b = sidak_p_global_u(Measured::exact(0.1_f64), Measured::new(1.0, 0.1).unwrap()).unwrap();
    assert_eq!(b.warning.unwrap().input, "trials");
}

#[test]
fn sidak_rejects_small_trials() {
    let r = sidak_p_global_u(Measured::exact(0.5_f64), Measured::exact(0.5));
    assert!(matches!(r, Err(UncertainError::Plain(_))));
}
