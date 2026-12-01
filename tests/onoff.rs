//! Tests of the on/off problem: the replay of every fixture row with the routes O and X,
//! and properties of the functions (route P).

mod common;

use common::Case;
use ricemath_phys_stats::onoff::{li_ma_z, onoff_profile_b, onoff_q};
use ricemath_phys_stats::{Error, Float};

fn li_ma_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![li_ma_z(c.count(0), c.count(1), c.arg(2))?])
}

fn profile_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![onoff_profile_b(
        c.count(0),
        c.count(1),
        c.arg(2),
        c.arg(3),
    )?])
}

fn q_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![onoff_q(c.count(0), c.count(1), c.arg(2), c.arg(3))?])
}

fn counts<T: Float>() -> [(usize, usize); 3] {
    let r = |r: common::Report| (r.rows, r.error_rows);
    [
        r(common::replay::<T, _>("li_ma_z", li_ma_case).unwrap()),
        r(common::replay::<T, _>("onoff_profile_b", profile_case).unwrap()),
        r(common::replay::<T, _>("onoff_q", q_case).unwrap()),
    ]
}

#[test]
fn replay_f64_and_f32() {
    assert_eq!(counts::<f64>(), [(15, 2), (11, 2), (10, 1)]);
    assert_eq!(counts::<f32>(), [(15, 2), (11, 2), (10, 1)]);
}

/// Route P: `li_ma_z` equals the signed root of `onoff_q` at `s = 0` with `tau = 1 / alpha`.
#[test]
fn li_ma_equals_signed_root_of_q() {
    for (n_on, n_off, alpha) in [(15_u32, 40_u32, 0.25_f64), (100, 200, 0.4), (50, 10, 1.0)] {
        let z = li_ma_z(n_on, n_off, alpha).unwrap();
        let q = onoff_q(n_on, n_off, 1.0 / alpha, 0.0).unwrap();
        let excess = f64::from(n_on) - alpha * f64::from(n_off);
        let root = if excess < 0.0 { -q.sqrt() } else { q.sqrt() };
        let scale = z.abs().max(root.abs());
        assert!(
            (z - root).abs() <= 1.0e-12 * scale,
            "{n_on} {n_off} {alpha}: z {z}, root {root}"
        );
    }
}

/// Route P: `onoff_q` is 0 at `s = n_on - n_off / tau`.
#[test]
fn q_at_best_signal_is_zero() {
    let (n_on, n_off, tau) = (40_u32, 100_u32, 4.0_f64);
    let s_hat = f64::from(n_on) - f64::from(n_off) / tau;
    let q = onoff_q(n_on, n_off, tau, s_hat).unwrap();
    assert!(q <= 1.0e-12, "{q}");
}

/// Route P: `onoff_profile_b` solves `n_on / (s + b) - 1 + n_off / b - tau = 0`.
#[test]
fn profile_b_solves_the_score() {
    let cases = [
        (10_u32, 20_u32, 2.0_f64, 3.0_f64),
        (0, 5, 1.0, 2.0),
        (100, 1000, 10.0, 1.0e8),
    ];
    for (n_on, n_off, tau, s) in cases {
        let b = onoff_profile_b(n_on, n_off, tau, s).unwrap();
        assert!(b > 0.0, "{n_on} {n_off} {tau} {s} b {b}");
        let on_term = f64::from(n_on) / (s + b);
        let off_term = f64::from(n_off) / b;
        let residual = on_term - 1.0 + off_term - tau;
        let scale = on_term.abs() + 1.0 + off_term.abs() + tau.abs();
        assert!(
            residual.abs() <= 1.0e-12 * scale,
            "{n_on} {n_off} {tau} {s}: residual {residual}, scale {scale}"
        );
    }
}

/// Route P: `li_ma_z` has the sign of `n_on - alpha n_off`, and is 0 on the balance.
#[test]
fn li_ma_sign_follows_excess() {
    let samples = [
        (15_u32, 40_u32, 0.25_f64),
        (0, 10, 0.2),
        (10, 0, 0.2),
        (10, 20, 0.5),
        (3, 100, 0.1),
        (50, 10, 1.0),
    ];
    for (n_on, n_off, alpha) in samples {
        let z = li_ma_z(n_on, n_off, alpha).unwrap();
        let excess = f64::from(n_on) - alpha * f64::from(n_off);
        if excess > 0.0 {
            assert!(z > 0.0, "{n_on} {n_off} {alpha} {z}");
        } else if excess < 0.0 {
            assert!(z < 0.0, "{n_on} {n_off} {alpha} {z}");
        } else {
            assert_eq!(z.to_bits(), 0.0_f64.to_bits(), "{n_on} {n_off} {alpha}");
        }
    }
}

/// Route P: the stable branch at a large signal stays finite and positive.
#[test]
fn profile_b_large_signal_is_finite() {
    let b = onoff_profile_b(100, 1000, 10.0_f64, 1.0e8).unwrap();
    assert!(b.is_finite() && b > 0.0, "{b}");
}
