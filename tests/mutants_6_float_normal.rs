//! Boundary tests that kill mutants of `discovery_count` the older tests did not catch.
//! The other missed mutants of this file set are equivalent; see `docs/mutants/6-float-normal.md`.

use ricemath_phys_stats::{discovery_count, normal_sf, poisson_sf};

/// The next larger `f64` above a positive finite value.
fn next_up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}

/// The next smaller `f64` below a positive finite value.
fn next_down(x: f64) -> f64 {
    f64::from_bits(x.to_bits() - 1)
}

/// A significance `z > 0` with `normal_sf(z) == target` exactly, searched near the root
/// by bisection and then one ulp at a time; `None` when no `z` near the root hits it.
fn z_with_tail(target: f64) -> Option<f64> {
    let (mut lo, mut hi) = (0.0_f64, 8.0_f64);
    for _ in 0..1100 {
        let mid = f64::midpoint(lo, hi);
        if mid <= lo || mid >= hi {
            break;
        }
        if normal_sf(mid).ok()? > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let mut z = lo;
    for _ in 0..64 {
        z = next_down(z);
    }
    for _ in 0..128 {
        // Both values are positive, so equal bits mean equal values.
        if normal_sf(z).ok()?.to_bits() == target.to_bits() {
            return Some(z);
        }
        z = next_up(z);
    }
    None
}

/// Kills `src/counting.rs` `discovery_count`: `sf(hi, b) > p0` to `>=` in the doubling loop.
/// When `P(N >= 1) == Q(z)` exactly, the least count with `P(N >= n) <= Q(z)` is 1; the
/// mutant doubles past the tie and answers 2.
#[test]
fn discovery_count_tie_at_first_doubling_step_answers_one() {
    let mut b = 0.2_f64;
    let mut ties = 0_u32;
    for _ in 0..64 {
        b = next_up(b);
        let p1 = poisson_sf(1_u32, b).unwrap();
        if let Some(z) = z_with_tail(p1) {
            ties += 1;
            assert_eq!(discovery_count(b, z), Ok(1), "b = {b:e}, z = {z:e}");
            // The first larger z with a smaller tail needs a count above 1.
            let mut z2 = next_up(z);
            while normal_sf(z2).unwrap() >= p1 {
                z2 = next_up(z2);
            }
            assert!(discovery_count(b, z2).unwrap() > 1);
        }
    }
    assert!(
        ties > 0,
        "no exact tie between P(N >= 1) and Q(z) was found"
    );
}

/// The same tie at a larger count: `P(N >= 4) == Q(z)` for a mean above 1. The real code
/// stops doubling at `hi == 4` and answers at most 4; the mutant doubles to 8 and answers 5.
#[test]
fn discovery_count_tie_is_inclusive_for_larger_mean() {
    let mut b = 1.5_f64;
    let mut ties = 0_u32;
    for _ in 0..256 {
        b = next_up(b);
        let p4 = poisson_sf(4_u32, b).unwrap();
        if let Some(z) = z_with_tail(p4) {
            ties += 1;
            let n = discovery_count(b, z).unwrap();
            assert!(poisson_sf(n, b).unwrap() <= p4);
            assert!(n <= 4, "b = {b:e}, z = {z:e}, n = {n}");
            assert!(poisson_sf(n - 1, b).unwrap() > p4);
        }
    }
    assert!(
        ties > 0,
        "no exact tie between P(N >= 4) and Q(z) was found"
    );
}
