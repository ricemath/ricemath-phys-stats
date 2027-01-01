//! Tests of the look-elsewhere functions: the replay of every fixture row (routes O and X) and
//! properties of the functions (route P).

mod common;

use ricemath_phys_stats::Float;
use ricemath_phys_stats::lee::{gross_vitells_p_global, sidak_p_global, trials_factor};
use ricemath_phys_stats::normal::normal_sf;

fn counts<T: Float>() -> [(usize, usize); 3] {
    let r = |r: common::Report| (r.rows, r.error_rows);
    [
        r(common::replay::<T, _>("gross_vitells_p_global", |c| {
            Ok(vec![gross_vitells_p_global(c.arg(0), c.arg(1), c.arg(2))?])
        })
        .unwrap()),
        r(common::replay::<T, _>("trials_factor", |c| {
            Ok(vec![trials_factor(c.arg(0), c.arg(1), c.arg(2))?])
        })
        .unwrap()),
        r(common::replay::<T, _>("sidak_p_global", |c| {
            Ok(vec![sidak_p_global(c.arg(0), c.arg(1))?])
        })
        .unwrap()),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(counts::<f64>(), [(10, 2), (8, 2), (13, 4)]);
}

#[test]
fn replay_f32() {
    assert_eq!(counts::<f32>(), [(9, 2), (8, 2), (13, 4)]);
}

/// Route P: the global p-value is at least the local one, and equals it for `n_ref = 0`.
#[test]
fn global_at_least_local() {
    for q in [0.0_f64, 1.0, 4.0, 9.0, 25.0] {
        let local = normal_sf(q.sqrt()).unwrap();
        let g = gross_vitells_p_global(q, 3.0, 1.0).unwrap();
        assert!(g >= local, "{q}");
        let g0 = gross_vitells_p_global(q, 0.0, 1.0).unwrap();
        assert_eq!(g0.to_bits(), local.to_bits(), "{q}");
    }
}

/// Route P: the trials factor is 1 for `n_ref = 0` and rises with `n_ref`.
#[test]
fn trials_factor_rises() {
    let one = trials_factor(9.0_f64, 0.0, 1.0).unwrap();
    assert_eq!(one.to_bits(), 1.0_f64.to_bits());
    let mut last = 1.0_f64;
    for n in [1.0_f64, 2.0, 5.0, 10.0] {
        let t = trials_factor(9.0, n, 1.0).unwrap();
        assert!(t > last, "{n}");
        last = t;
    }
}

/// Route P: Sidak for a tiny p. The textbook form `1 - (1 - p)^N` gives a wrong value for
/// `p = 1e-12` (`1 - p` loses the digits of `p`), so the result is compared with the expansion `N p (1 - (N - 1) p / 2)`
/// (`1e-10` to 5e-11 relative; the exact value is not `1e-10`).
#[test]
fn sidak_small_p_and_limits() {
    let s = sidak_p_global(1e-12_f64, 100.0).unwrap();
    let want = 1e-10 * (1.0 - 99.0 * 1e-12 / 2.0);
    // The alternating binomial terms decrease here. The next term bounds
    // the quadratic truncation; the quadratic term bounds the linear one.
    let quadratic = 100.0 * 99.0 * 1e-24 / 2.0;
    let cubic = 100.0 * 99.0 * 98.0 * 1e-36 / 6.0;
    let rounding = 16.0 * f64::EPSILON * want;
    assert!((s - want).abs() <= cubic + rounding, "{s}");
    assert!((s - 1e-10).abs() <= quadratic + rounding, "{s}");
    let one = sidak_p_global(1.0_f64, 5.0).unwrap();
    assert_eq!(one.to_bits(), 1.0_f64.to_bits());
    let zero = sidak_p_global(0.0_f64, 5.0).unwrap();
    assert_eq!(zero.to_bits(), 0.0_f64.to_bits());
}

/// Route P: Sidak rises with the number of trials.
#[test]
fn sidak_rises_with_trials() {
    let mut last = 0.0_f64;
    for n in [1.0_f64, 2.0, 10.0, 100.0] {
        let s = sidak_p_global(0.01, n).unwrap();
        assert!(s > last, "{n}");
        last = s;
    }
}
