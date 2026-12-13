//! Tests at the places of the 10 mutants that the tests of the crate did not catch in
//! `src/float.rs`, `src/normal.rs`, `src/asymptotic.rs`, `src/counting.rs` and `src/lee.rs`
//! (see `docs/mutants/11-float-normal.md`). All 10 are equivalent: no test can tell them from
//! the real code. These tests pin the code facts that make them equal. Reference values are
//! exact: the order of the IEEE floats and exact identities.

use ricemath_phys_stats::{
    Error, Float, cls_from_q, discovery_count, normal_sf, trials_factor, z_from_p,
};

/// `f64_to_f32` and `f32_to_f64`: listed `f32` values widen exactly and narrow back to the same
/// bits, below, at and above the exponent edge 897, with both signs.
#[test]
fn f32_round_trip_is_exact_around_the_normal_edge() {
    for bits in [
        0x0000_0001_u32,
        0x007f_ffff,
        0x0080_0000,
        0x0080_0001,
        0x0100_0001,
        0x3f80_0000,
        0x7f7f_ffff,
    ] {
        for sign in [0_u32, 0x8000_0000] {
            let wide = <f32 as Float>::to_f64(f32::from_bits(bits | sign));
            assert_eq!(wide.to_bits() >> 63, u64::from(sign >> 31));
            assert_eq!(<f32 as Float>::from_f64(wide).to_bits(), bits | sign);
        }
    }
}

/// Infinities and NaNs keep sign, quiet bit and high payload bits in both directions.
#[test]
fn special_values_keep_sign_and_payload() {
    assert_eq!(
        <f32 as Float>::from_f64(f64::INFINITY).to_bits(),
        0x7f80_0000
    );
    assert_eq!(
        <f32 as Float>::from_f64(f64::NEG_INFINITY).to_bits(),
        0xff80_0000
    );
    let narrow = <f32 as Float>::from_f64(f64::from_bits(0xfff0_0000_2000_0000));
    assert_eq!(narrow.to_bits(), 0xffc0_0001);
    let wide = <f32 as Float>::to_f64(f32::from_bits(0xffc0_0001));
    assert_eq!(wide.to_bits(), 0xfff8_0000_2000_0000);
}

/// `z_from_p` at and next to one half.
#[test]
fn z_from_p_around_one_half() {
    assert_eq!(z_from_p(0.5_f64).map(f64::to_bits), Ok(0.0_f64.to_bits()));
    assert_eq!(z_from_p(0.5_f32).map(f32::to_bits), Ok(0.0_f32.to_bits()));
    let below = f64::from_bits(0.5_f64.to_bits() - 1);
    let above = f64::from_bits(0.5_f64.to_bits() + 1);
    assert!(z_from_p(below).unwrap() >= 0.0);
    assert!(z_from_p(above).unwrap() <= 0.0);
    let p = normal_sf(1.0_f64).unwrap();
    assert!((z_from_p(p).unwrap() - 1.0).abs() < 1e-12);
}

/// `discovery_count`: the count grows with z and stays below the limit.
#[test]
fn discovery_count_limit_is_a_status() {
    let n = discovery_count(1.0_f64, 3.0).unwrap();
    assert!((1..1_000_000).contains(&n));
    let m = discovery_count(1.0_f64, 30.0).unwrap();
    assert!(m > n && m < 1_000_000);
}

/// `trials_factor`: a value below the crossing and `NoValue` above it.
#[test]
fn trials_factor_status_on_each_side() {
    assert_eq!(trials_factor(100.0_f64, 0.0, 0.0), Ok(1.0));
    assert!(matches!(
        trials_factor(2500.0_f64, 0.0, 0.0),
        Err(Error::NoValue { .. })
    ));
}

/// `cls_from_q`: a normal denominator gives a value in (0, 1]; a far-negative argument of the
/// normal CDF gives `NoValue`.
#[test]
fn cls_from_q_status_on_each_side() {
    let v = cls_from_q(1.0_f64, 4.0).unwrap();
    assert!(v > 0.0 && v <= 1.0);
    assert!(matches!(
        cls_from_q(40000.0_f64, 0.0),
        Err(Error::NoValue { .. })
    ));
}
