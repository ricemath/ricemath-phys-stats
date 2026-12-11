//! Tests at the places of the 9 mutants that the tests of the crate did not catch in
//! `src/float.rs`, `src/normal.rs`, `src/counting.rs` and `src/lee.rs` (see
//! `docs/mutants/10-float-normal.md`). All 9 are equivalent: no test can tell them from the real
//! code. These tests pin the code facts that make them equal, so a later change that breaks a
//! fact is seen. Reference values are exact: the order of the IEEE floats and exact identities.

use ricemath_phys_stats::{Error, Float, discovery_count, normal_sf, trials_factor, z_from_p};

/// `f64_to_f32` and `f32_to_f64`: every listed `f32` widens exactly and narrows back to the
/// same bits, in the subnormal branch (exponent field below 897), at the edge 897 and above it,
/// with both signs. This pins the `|` operators and the `exponent < 897` comparison.
#[test]
fn f32_round_trip_is_exact_around_the_normal_edge() {
    let patterns = [
        0x0000_0001_u32,
        0x0000_0002,
        0x007f_ffff,
        0x0080_0000,
        0x0080_0001,
        0x00ff_ffff,
        0x0100_0000,
        0x0100_0001,
        0x3f80_0000,
        0x7f7f_ffff,
    ];
    for bits in patterns {
        for sign in [0_u32, 0x8000_0000] {
            let v = f32::from_bits(bits | sign);
            let wide = <f32 as Float>::to_f64(v);
            assert_eq!(
                wide.to_bits() >> 63,
                u64::from(sign >> 31),
                "sign, bits {bits:#x}"
            );
            assert_eq!(
                <f32 as Float>::from_f64(wide).to_bits(),
                bits | sign,
                "bits {bits:#x}"
            );
        }
    }
}

/// `f64_to_f32`, the quiet bit and `fraction >> 29`: infinities keep their sign and a NaN
/// keeps its sign, its quiet bit and the high payload bits.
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

/// `z_from_p`, `p > HALF`: at `p == 0.5` the result is `+0.0`, and the floats next to it have
/// the sign of their side. The `z_new < z` loop gives the same value when it stops.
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

/// `discovery_count`, `hi > MAX_COUNT`: `hi` is a power of two, so `1_000_000` is never `hi`.
/// A normal call returns a count, and a huge significance gives an error.
#[test]
fn discovery_count_limit_is_a_status() {
    let n = discovery_count(1.0_f64, 3.0).unwrap();
    assert!((1..1_000_000).contains(&n));
    assert!(matches!(
        discovery_count(1.0_f64, 30.0),
        Err(Error::NoValue { .. })
    ));
}

/// `trials_factor`, `p_local < MIN_POSITIVE`: the factor is a value below the crossing and
/// `NoValue` above it.
#[test]
fn trials_factor_status_on_each_side() {
    assert_eq!(trials_factor(100.0_f64, 0.0, 0.0), Ok(1.0));
    assert!(matches!(
        trials_factor(2500.0_f64, 0.0, 0.0),
        Err(Error::NoValue { .. })
    ));
}
