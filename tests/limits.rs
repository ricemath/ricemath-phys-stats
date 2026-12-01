//! Tests of the classical Poisson limits (seed): the replay of every fixture row with the
//! routes O and X, and properties of the functions (route P).

mod common;

use common::Case;
use ricemath_phys_stats::limits::{central_interval, lower_limit, upper_limit};
use ricemath_phys_stats::poisson::{poisson_cdf, poisson_sf};
use ricemath_phys_stats::{Error, Float};

fn up_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![upper_limit(c.count(0), c.arg(1))?])
}

fn lo_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![lower_limit(c.count(0), c.arg(1))?])
}

fn central_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(central_interval(c.count(0), c.arg(1))?.to_vec())
}

fn counts<T: Float>() -> [(usize, usize); 3] {
    let r = |r: common::Report| (r.rows, r.error_rows);
    [
        r(common::replay::<T, _>("upper_limit", up_case).unwrap()),
        r(common::replay::<T, _>("lower_limit", lo_case).unwrap()),
        r(common::replay::<T, _>("central_interval", central_case).unwrap()),
    ]
}

#[test]
fn replay_f64_and_f32() {
    assert_eq!(counts::<f64>(), [(17, 5), (14, 3), (16, 2)]);
    assert_eq!(counts::<f32>(), [(17, 5), (14, 3), (16, 2)]);
}

/// Route P: the limits solve their equations, rise with `n` and with `cl`, and enclose `n`.
#[test]
fn equations_and_order() {
    let mut last = 0.0_f64;
    for n in 0_u32..40 {
        let up = upper_limit(n, 0.9_f64).unwrap();
        assert!(up > last && up > f64::from(n), "{n}");
        last = up;
        assert!((poisson_cdf(n, up).unwrap() - 0.1).abs() < 1e-14, "{n}");
        assert!(upper_limit(n, 0.95_f64).unwrap() > up, "{n}");
        let [a, b] = central_interval(n, 0.9_f64).unwrap();
        assert!(a <= f64::from(n) && b > f64::from(n), "{n}");
        if n > 0 {
            let lo = lower_limit(n, 0.9_f64).unwrap();
            assert!(lo < f64::from(n), "{n}");
            assert!((poisson_sf(n, lo).unwrap() - 0.1).abs() < 1e-14, "{n}");
        }
    }
}

/// Route P: `n = 0` has the closed forms `-ln(1 - cl)` and `-ln((1 - cl) / 2)`.
#[test]
fn zero_count_closed_form() {
    for cl in [0.5_f64, 0.9, 0.95, 0.99] {
        let up = upper_limit(0, cl).unwrap();
        assert!(
            (up + (1.0 - cl).ln()).abs() <= 4.0 * f64::EPSILON * up,
            "{cl}"
        );
        let [lo, hi] = central_interval(0, cl).unwrap();
        assert_eq!(lo.to_bits(), 0);
        assert!(
            (hi + ((1.0 - cl) * 0.5).ln()).abs() <= 4.0 * f64::EPSILON * hi,
            "{cl}"
        );
    }
}
