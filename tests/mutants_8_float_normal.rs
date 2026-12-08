//! Tests at the places of the mutants that the tests of the crate did not catch in
//! `src/float.rs`, `src/normal.rs`, `src/poisson.rs`, `src/asymptotic.rs`, `src/counting.rs`
//! and `src/lee.rs` (see `docs/mutants/8-float-normal.md`). The two comparisons with
//! `MIN_POSITIVE` (`cls_from_q`, `trials_factor`) differ from their `<=` mutants only for an
//! input whose tail probability is exactly `MIN_POSITIVE`. These tests scan the floats next to
//! the crossing, check that no float gives that exact value, and check the status on each side.
//! Reference values are exact: the IEEE constant `MIN_POSITIVE` and the order of the floats.

use ricemath_phys_stats::{Error, Float, cls_from_q, normal_cdf, normal_sf, trials_factor};

/// Ulps to scan on each side of a crossing.
const HALF_WIDTH: u32 = 60_000;

/// The least float `x` in `[lo, hi]` (both positive) with `f(x) < MIN_POSITIVE`, for a
/// decreasing `f`, found by bisection on the bit pattern.
fn crossing<T: Float>(lo: T, hi: T, f: &impl Fn(T) -> T, step: impl Fn(T, T) -> T) -> T {
    let (mut a, mut b) = (lo, hi);
    assert!(f(a) >= T::MIN_POSITIVE && f(b) < T::MIN_POSITIVE);
    for _ in 0..200 {
        let m = step(a, b);
        if m <= a || m >= b {
            break;
        }
        if f(m) < T::MIN_POSITIVE {
            b = m;
        } else {
            a = m;
        }
    }
    b
}

fn mid32(a: f32, b: f32) -> f32 {
    f32::from_bits(a.to_bits() + (b.to_bits() - a.to_bits()) / 2)
}

fn mid64(a: f64, b: f64) -> f64 {
    f64::from_bits(a.to_bits() + (b.to_bits() - a.to_bits()) / 2)
}

/// Counts the floats in the window around `c` where `f` is exactly `MIN_POSITIVE`.
fn exact_hits32(c: f32, f: &impl Fn(f32) -> f32) -> u32 {
    let base = c.to_bits();
    (base - HALF_WIDTH..=base + HALF_WIDTH)
        .map(f32::from_bits)
        .filter(|&x| f(x).to_bits() == f32::MIN_POSITIVE.to_bits())
        .fold(0, |n, _| n + 1)
}

fn exact_hits64(c: f64, f: &impl Fn(f64) -> f64) -> u32 {
    let base = c.to_bits();
    (base - u64::from(HALF_WIDTH)..=base + u64::from(HALF_WIDTH))
        .map(f64::from_bits)
        .filter(|&x| f(x).to_bits() == f64::MIN_POSITIVE.to_bits())
        .fold(0, |n, _| n + 1)
}

/// `src/asymptotic.rs` `cls_from_q`, `denominator < T::MIN_POSITIVE`: with `q_asimov = 0`
/// the denominator is `Phi(-sqrt q)`. No float near the crossing gives it exactly
/// `MIN_POSITIVE`, and the status changes from `Ok(1)` to `NoValue` across the crossing.
#[test]
fn cls_from_q_denominator_never_exactly_min_positive() {
    let f32_den = |x: f32| normal_cdf(-x).unwrap();
    let c32 = crossing(12.0_f32, 14.5, &f32_den, mid32);
    assert_eq!(exact_hits32(c32, &f32_den), 0);
    let below = f32::from_bits(c32.to_bits() - 1);
    assert_eq!(cls_from_q(below * below, 0.0), Ok(1.0));
    assert!(matches!(
        cls_from_q(c32 * c32, 0.0),
        Err(Error::NoValue { .. })
    ));

    let f64_den = |x: f64| normal_cdf(-x).unwrap();
    let c64 = crossing(30.0_f64, 45.0, &f64_den, mid64);
    assert_eq!(exact_hits64(c64, &f64_den), 0);
    let below = f64::from_bits(c64.to_bits() - 1);
    assert_eq!(cls_from_q(below * below, 0.0), Ok(1.0));
    assert!(matches!(
        cls_from_q(c64 * c64, 0.0),
        Err(Error::NoValue { .. })
    ));
}

/// `src/lee.rs` `trials_factor`, `p_local < T::MIN_POSITIVE`: `p_local = Q(sqrt q)`. No float
/// `q` near the crossing gives it exactly `MIN_POSITIVE`; with `n_ref = 0` the factor is
/// exactly 1 below the crossing and the status is `NoValue` above it.
#[test]
fn trials_factor_p_local_never_exactly_min_positive() {
    let f32_p = |q: f32| normal_sf(q.sqrt()).unwrap();
    let c32 = crossing(100.0_f32, 300.0, &f32_p, mid32);
    assert_eq!(exact_hits32(c32, &f32_p), 0);
    let below = f32::from_bits(c32.to_bits() - 1);
    assert_eq!(trials_factor(below, 0.0, 0.0), Ok(1.0));
    assert!(matches!(
        trials_factor(c32, 0.0, 0.0),
        Err(Error::NoValue { .. })
    ));

    let f64_p = |q: f64| normal_sf(q.sqrt()).unwrap();
    let c64 = crossing(900.0_f64, 2000.0, &f64_p, mid64);
    assert_eq!(exact_hits64(c64, &f64_p), 0);
    let below = f64::from_bits(c64.to_bits() - 1);
    assert_eq!(trials_factor(below, 0.0, 0.0), Ok(1.0));
    assert!(matches!(
        trials_factor(c64, 0.0, 0.0),
        Err(Error::NoValue { .. })
    ));
}
