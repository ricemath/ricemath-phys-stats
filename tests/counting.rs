//! Tests of the counting significance: replay of every fixture row (routes O and X) and route P.

mod common;

use common::Case;
use ricemath_phys_stats::counting::{discovery_count, discovery_p_value, lr_discovery_z};
use ricemath_phys_stats::normal::normal_sf;
use ricemath_phys_stats::poisson::poisson_sf;
use ricemath_phys_stats::{Error, Float};

fn p_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(discovery_p_value(c.count(0), c.arg(1))?.to_vec())
}

fn z_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![lr_discovery_z(c.count(0), c.arg(1))?])
}

fn n_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    // `discovery_count` returns a count, so the float type is not fixed by the result vector.
    Ok(common::counts(&[discovery_count(
        c.arg::<T>(0),
        c.arg::<T>(1),
    )?]))
}

fn counts<T: Float>() -> [(usize, usize); 3] {
    let r = |report: common::Report| (report.rows, report.error_rows);
    [
        r(common::replay::<T, _>("discovery_p_value", p_case).unwrap()),
        r(common::replay::<T, _>("lr_discovery_z", z_case).unwrap()),
        r(common::replay::<T, _>("discovery_count", n_case).unwrap()),
    ]
}

#[test]
fn replay_f64_and_f32() {
    assert_eq!(counts::<f64>(), [(29, 5), (15, 3), (14, 3)]);
    assert_eq!(counts::<f32>(), [(29, 5), (15, 3), (14, 3)]);
}

/// Route P: the p-value falls and the significance rises as the count rises.
#[test]
fn p_falls_and_z_rises() {
    p_falls_and_z_rises_at(3.2_f64);
    p_falls_and_z_rises_at(3.2_f32);
}

fn p_falls_and_z_rises_at<T: Float>(b: T) {
    let mut prev_p = T::INFINITY;
    let mut prev_z = -T::INFINITY;
    for n in [4_u32, 6, 8, 10, 15] {
        let [p, z] = discovery_p_value(n, b).unwrap();
        assert!(p < prev_p, "{n} {p} {prev_p}");
        assert!(z > prev_z, "{n} {z} {prev_z}");
        prev_p = p;
        prev_z = z;
    }
}

/// Route P: the likelihood-ratio significance is 0 on the background and has the sign of `n - b`.
#[test]
fn lr_zero_on_the_background_and_follows_the_sign() {
    assert_eq!(lr_discovery_z(3, 3.0_f64).unwrap().to_bits(), 0);
    assert_eq!(lr_discovery_z(3, 3.0_f32).unwrap().to_bits(), 0);
    // Below the background the significance is negative; above it, positive.
    for (n, b) in [(0_u32, 3.0_f64), (1, 3.0), (2, 3.5), (4, 3.2), (10, 3.2)] {
        let z = lr_discovery_z(n, b).unwrap();
        if f64::from(n) < b {
            assert!(z < 0.0, "{n} {b} {z}");
        } else {
            assert!(z > 0.0, "{n} {b} {z}");
        }
    }
    let below = lr_discovery_z(1, 4.0_f32).unwrap();
    let above = lr_discovery_z(6, 3.0_f32).unwrap();
    assert!(below < 0.0);
    assert!(above > 0.0);
}

/// Route P: `discovery_count(b, 5)` is the smallest `n` with `P(N >= n; b) <= Q(5)`.
#[test]
fn discovery_count_is_the_smallest() {
    discovery_count_is_the_smallest_at(1.0_f64);
    discovery_count_is_the_smallest_at(10.0_f64);
    discovery_count_is_the_smallest_at(100.0_f64);
    discovery_count_is_the_smallest_at(1.0_f32);
    discovery_count_is_the_smallest_at(10.0_f32);
    discovery_count_is_the_smallest_at(100.0_f32);
}

fn discovery_count_is_the_smallest_at<T: Float>(b: T) {
    let z = T::from(5_u16);
    let p0 = normal_sf(z).unwrap();
    let n = discovery_count(b, z).unwrap();
    assert!(n >= 1, "{b} {n}");
    let pass = poisson_sf(n, b).unwrap();
    assert!(pass <= p0, "{b} {n} {pass} {p0}");
    let fail = poisson_sf(n - 1, b).unwrap();
    assert!(fail > p0, "{b} {n} {fail} {p0}");
}

/// Route P: near `n = b` the stable form keeps the digits that `n ln(n / b) - n + b` cancels.
#[test]
fn lr_near_equality_keeps_digits() {
    let (_name, rows) = common::cases::<f64>().unwrap();
    let want = rows
        .iter()
        .find(|c| c.function == "lr_discovery_z" && c.label == "1000_1000.5")
        .unwrap()
        .o;
    let z = lr_discovery_z(1000, 1000.5_f64).unwrap();
    let err = (z - want).abs();
    assert!(err <= 1e-10 * want.abs(), "{z} {want} {err}");
}

/// Route P: `f32` and `f64` agree for a moderate count over a known background.
#[test]
fn f32_agrees_with_f64() {
    let [p64, z64] = discovery_p_value(10, 3.2_f64).unwrap();
    let [p32, z32] = discovery_p_value(10, 3.2_f32).unwrap();
    let p_err = (f64::from(p32) - p64).abs();
    let z_err = (f64::from(z32) - z64).abs();
    assert!(p_err <= 1e-5 * p64.abs(), "{p32} {p64}");
    assert!(z_err <= 1e-5 * z64.abs(), "{z32} {z64}");
}
