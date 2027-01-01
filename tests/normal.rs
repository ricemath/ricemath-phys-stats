//! Tests of the Gaussian tails (seed): the replay of every fixture row with the routes O and X,
//! and properties of the functions (route P).

mod common;
#[path = "support/sverif_bounds.rs"]
mod sverif_bounds;

use common::Case;
use ricemath_phys_stats::normal::{normal_cdf, normal_sf, z_from_p};
use ricemath_phys_stats::{Error, Float};

fn sf_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![normal_sf(c.arg(0))?])
}

fn cdf_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![normal_cdf(c.arg(0))?])
}

fn z_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![z_from_p(c.arg(0))?])
}

fn counts<T: Float>() -> [(usize, usize); 3] {
    let r = |r: common::Report| (r.rows, r.error_rows);
    [
        r(common::replay::<T, _>("normal_sf", sf_case).unwrap()),
        r(common::replay::<T, _>("normal_cdf", cdf_case).unwrap()),
        r(common::replay::<T, _>("z_from_p", z_case).unwrap()),
    ]
}

#[test]
fn replay_f64_and_f32() {
    assert_eq!(counts::<f64>(), [(20, 1), (13, 1), (23, 7)]);
    assert_eq!(counts::<f32>(), [(16, 1), (11, 1), (23, 10)]);
    let x = common::replay::<f64, _>("z_from_p", z_case).unwrap().x_rows;
    assert!(x > 10, "{x}");
}

/// Route P: `Q(z) + Q(-z) = 1` within the rounding of the sum, and `Phi(z) = Q(-z)` (bits).
#[test]
fn symmetry() {
    for z in [0.0_f64, 0.1, 0.5, 1.0, 1.96, 3.0, 6.0] {
        let (a, b) = (normal_sf(z).unwrap(), normal_sf(-z).unwrap());
        assert!((a + b - 1.0).abs() <= 2.0 * f64::EPSILON, "{z}");
        assert_eq!(normal_cdf(z).unwrap().to_bits(), b.to_bits());
    }
}

/// Route P: `z_from_p` inverts `normal_sf` where the p-value keeps the digits (`z >= 0`), and
/// `z_from_p(1 - p) = -z_from_p(p)` (exact for `p` in `[0.5, 1)`, the subtraction is exact).
#[test]
fn round_trip_and_reflection() {
    for z in [0.25_f64, 1.0, 2.5, 5.0, 8.0, 20.0, 37.0] {
        let back = z_from_p(normal_sf(z).unwrap()).unwrap();
        assert!((back - z).abs() <= 1e-14 * z, "{z} {back}");
    }
    for p in [0.6_f64, 0.75, 0.9, 0.999] {
        let a = z_from_p(p).unwrap();
        let b = z_from_p(1.0 - p).unwrap();
        assert_eq!(a.to_bits(), (-b).to_bits(), "{p}");
    }
    let z = z_from_p(1e-30_f32).unwrap();
    sverif_bounds::assert_row("z_from_p", "1e-30", 0, z);
}

/// Route P: the tails fall monotonically, also deep in the tail where `1 - Phi` would be 0.
#[test]
fn monotone_tail() {
    let mut last = 1.0_f64;
    for k in 0..=75 {
        let z = f64::from(k) * 0.5;
        let p = normal_sf(z).unwrap();
        assert!(p < last && p > 0.0, "{z}");
        last = p;
    }
}
