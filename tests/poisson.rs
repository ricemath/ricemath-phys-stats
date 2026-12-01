//! Tests of the Poisson probabilities (seed): the replay of every fixture row with the routes
//! O and X, and properties of the functions (route P).

mod common;

use common::Case;
use ricemath_phys_stats::poisson::{poisson_cdf, poisson_pmf, poisson_sf};
use ricemath_phys_stats::{Error, Float};

fn pmf_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![poisson_pmf(c.count(0), c.arg(1))?])
}

fn cdf_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![poisson_cdf(c.count(0), c.arg(1))?])
}

fn sf_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![poisson_sf(c.count(0), c.arg(1))?])
}

fn counts<T: Float>() -> [(usize, usize); 3] {
    let r = |r: common::Report| (r.rows, r.error_rows);
    [
        r(common::replay::<T, _>("poisson_pmf", pmf_case).unwrap()),
        r(common::replay::<T, _>("poisson_cdf", cdf_case).unwrap()),
        r(common::replay::<T, _>("poisson_sf", sf_case).unwrap()),
    ]
}

#[test]
fn replay_f64_and_f32() {
    assert_eq!(counts::<f64>(), [(24, 5), (20, 3), (17, 3)]);
    assert_eq!(counts::<f32>(), [(22, 5), (20, 3), (17, 3)]);
}

/// Route P: `P(N <= n) + P(N >= n + 1) = 1` and `P(N <= n) = P(N <= n - 1) + P(N = n)`.
#[test]
fn sums_close() {
    for mu in [0.3_f64, 4.0, 37.5, 1000.0] {
        for n in [0_u32, 1, 5, 30, 1000, 1200] {
            let c = poisson_cdf(n, mu).unwrap();
            let s = poisson_sf(n + 1, mu).unwrap();
            assert!((c + s - 1.0).abs() <= 1e-13, "{n} {mu}");
            if n > 0 {
                let below = poisson_cdf(n - 1, mu).unwrap();
                let p = poisson_pmf(n, mu).unwrap();
                assert!((below + p - c).abs() <= 1e-13 * c, "{n} {mu}");
            }
        }
    }
}

/// Route P: the recurrence `p(n + 1) = p(n) mu / (n + 1)` holds to a few ulps across the
/// branch at `n = 15` of the Stirling term and far from the mode.
#[test]
fn recurrence() {
    for mu in [2.5_f64, 15.5, 400.0] {
        for n in 1_u32..60 {
            let a = poisson_pmf(n, mu).unwrap() * mu / f64::from(n + 1);
            let b = poisson_pmf(n + 1, mu).unwrap();
            assert!((a - b).abs() <= 1e-13 * b, "{n} {mu}");
        }
    }
}

/// Route P: the saddle-point form keeps its digits at `n = mu = 10^6` in f32, where the
/// textbook form `exp(n ln mu - mu - ln n!)` has an exponent of about `1.2e7` and keeps none.
#[test]
fn large_counts_in_f32() {
    let p = poisson_pmf(1_000_000, 1e6_f32).unwrap();
    let want = 3.989_421_8e-4_f64; // 1 / sqrt(2 pi 1e6), less 1 / (12 n) relative
    assert!(
        (f64::from(p) - want * (1.0 - 1.0 / 12e6)).abs() < 1e-5 * want,
        "{p}"
    );
}
