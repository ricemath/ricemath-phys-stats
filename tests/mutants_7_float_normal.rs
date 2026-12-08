//! Boundary tests at the places of the mutants that the tests of the crate did not catch in
//! `src/float.rs`, `src/normal.rs`, `src/poisson.rs`, `src/asymptotic.rs`, `src/counting.rs`
//! and `src/lee.rs`. Each of those mutants is equivalent (see `docs/mutants/7-float-normal.md`):
//! these tests pin the code facts that make them equal, so a later change that breaks a fact
//! is seen. Reference values are exact: IEEE constants of `f32` and `f64` and exact identities.

use ricemath_phys_stats::{
    Float, cls_from_q, discovery_count, poisson_cdf, poisson_pmf, poisson_sf, trials_factor,
    z_from_p,
};

/// `src/float.rs` `f64_to_f32`, `exponent < 897`: the least normal `f32` is `2^-126`, an `f64`
/// with exponent field 897. It converts to the same bits by both branches of the comparison.
#[test]
fn f64_to_f32_at_least_normal_exponent_is_exact() {
    let least = f64::from(f32::MIN_POSITIVE);
    assert_eq!(
        <f32 as Float>::from_f64(least).to_bits(),
        f32::MIN_POSITIVE.to_bits()
    );
    assert_eq!(
        <f32 as Float>::from_f64(-least).to_bits(),
        (-f32::MIN_POSITIVE).to_bits()
    );
    // The largest f32 subnormal is exact too (exponent field 896, the subnormal branch).
    let sub = f32::from_bits(0x007f_ffff);
    assert_eq!(
        <f32 as Float>::from_f64(f64::from(sub)).to_bits(),
        0x007f_ffff
    );
}

/// `src/float.rs` `f64_to_f32` and `f32_to_f64`, the `|` operators: the sign bit and the
/// payload bits do not overlap, so a negative NaN keeps its sign and stays a NaN both ways.
#[test]
fn nan_sign_and_quiet_bit_survive_both_conversions() {
    let neg_nan = f64::from_bits(0xfff8_0000_0000_0001);
    let narrow = <f32 as Float>::from_f64(neg_nan);
    assert!(narrow.is_nan());
    assert!(narrow.is_sign_negative());
    let wide = <f32 as Float>::to_f64(f32::from_bits(0xffc0_0001));
    assert!(wide.is_nan());
    assert!(wide.is_sign_negative());
    // Infinity keeps its sign: the sign bit is outside the magnitude bits.
    assert_eq!(
        <f32 as Float>::from_f64(f64::NEG_INFINITY).to_bits(),
        f32::NEG_INFINITY.to_bits()
    );
}

/// `src/normal.rs` `z_from_p`, `p > T::HALF`: at `p == 0.5` the result is `+0.0` in both
/// types, whichever branch is taken.
#[test]
fn z_from_p_at_one_half_is_positive_zero() {
    assert_eq!(z_from_p(0.5_f64).map(f64::to_bits), Ok(0.0_f64.to_bits()));
    assert_eq!(z_from_p(0.5_f32).map(f32::to_bits), Ok(0.0_f32.to_bits()));
}

/// `src/poisson.rs` `lower`, `k > 0`: with `n == 0` the loop body is not needed, and
/// `P(N <= 0)` is the same value as `P(N = 0)`.
#[test]
fn poisson_cdf_at_zero_equals_pmf_at_zero() {
    for mu in [0.5_f64, 1.0, 3.0, 40.0] {
        assert_eq!(
            poisson_cdf(0_u32, mu).map(f64::to_bits),
            poisson_pmf(0_u32, mu).map(f64::to_bits),
            "mu = {mu}"
        );
    }
}

/// `src/poisson.rs` `upper`, `k < u32::MAX`: at the largest count and the smallest mean the
/// loop breaks on its tolerance, far below `u32::MAX`, and the tail is zero.
#[test]
fn poisson_sf_at_count_limit_ends_on_tolerance() {
    let tail = poisson_sf(1_000_000_u32, 1.0_f64).unwrap();
    assert_eq!(tail.to_bits(), 0.0_f64.to_bits());
}

/// `src/counting.rs` `discovery_count`, `hi > MAX_COUNT`: `hi` is a power of two and never
/// equals `1e6`, so a count past `2^19` is refused at `hi == 2^20`.
#[test]
fn discovery_count_past_the_count_limit_is_an_error() {
    assert!(discovery_count(2.0e6_f64, 5.0).is_err());
    assert!(discovery_count(1.0_f64, 3.0).is_ok());
}

/// `src/asymptotic.rs` `cls_from_q` and `src/lee.rs` `trials_factor`, the `MIN_POSITIVE`
/// checks: a tail that underflows to zero is an error, not a division by zero.
#[test]
fn underflowed_tail_is_an_error() {
    assert!(cls_from_q(1.0e6_f64, 0.0).is_err());
    assert!(trials_factor(1.0e6_f64, 1.0, 1.0).is_err());
    assert!(cls_from_q(4.0_f64, 4.0).is_ok());
}
