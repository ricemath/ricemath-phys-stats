//! Replay and property tests of the Asimov discovery and exclusion significances.

mod common;
#[path = "support/sverif_bounds.rs"]
mod sverif_bounds;

use ricemath_phys_stats::Float;
use ricemath_phys_stats::asimov::{asimov_discovery_z, asimov_discovery_z_unc, asimov_exclusion_z};

fn counts<T: Float>() -> [(usize, usize); 3] {
    let r = |report: common::Report| (report.rows, report.error_rows);
    [
        r(common::replay::<T, _>("asimov_discovery_z", |c| {
            Ok(vec![asimov_discovery_z(c.arg(0), c.arg(1))?])
        })
        .unwrap()),
        r(common::replay::<T, _>("asimov_discovery_z_unc", |c| {
            Ok(vec![asimov_discovery_z_unc(c.arg(0), c.arg(1), c.arg(2))?])
        })
        .unwrap()),
        r(common::replay::<T, _>("asimov_exclusion_z", |c| {
            Ok(vec![asimov_exclusion_z(c.arg(0), c.arg(1))?])
        })
        .unwrap()),
    ]
}

#[test]
fn replay_f64_and_f32() {
    assert_eq!(counts::<f64>(), [(22, 7), (19, 4), (15, 3)]);
    assert_eq!(counts::<f32>(), [(22, 7), (19, 4), (15, 3)]);
}

/// Route P: `Z0 > Z1 > 0`, and both approach `s / sqrt(b)` when the signal is tiny.
#[test]
fn discovery_above_exclusion() {
    let b = 100.0_f64;
    for s in [1e-8_f64, 1e-4, 0.1, 1.0, 10.0] {
        let disc = asimov_discovery_z(s, b).unwrap();
        let excl = asimov_exclusion_z(s, b).unwrap();
        assert!(disc > excl && excl > 0.0, "{s} {disc} {excl}");
        // Only the smallest signal is required to sit on `s / sqrt(b)`.
        if s <= 1e-8 {
            let approx = s / b.sqrt();
            // Integrating t/(1+t) and ln(1+t) bounds the relative departure
            // from s/sqrt(b) by x=s/b for 0<=x<=1; add the 16-eps row budget.
            let bound = (s / b + 16.0 * f64::EPSILON) * approx;
            assert!((disc - approx).abs() <= bound, "{disc} {approx}");
            assert!((excl - approx).abs() <= bound, "{excl} {approx}");
        }
    }
}

/// Route P: `sigma_b = 0` is the plain discovery significance, bit for bit.
#[test]
fn zero_uncertainty_matches_bits() {
    for (s, b) in [
        (0.0_f64, 1.0),
        (1e-8, 100.0),
        (1.0, 1.0),
        (5.0, 10.0),
        (10.0, 3.0),
    ] {
        let plain = asimov_discovery_z(s, b).unwrap();
        let unc = asimov_discovery_z_unc(s, b, 0.0).unwrap();
        assert_eq!(unc.to_bits(), plain.to_bits(), "{s} {b}");
    }
    for (s, b) in [(0.0_f32, 1.0), (1e-4, 100.0), (5.0, 10.0)] {
        let plain = asimov_discovery_z(s, b).unwrap();
        let unc = asimov_discovery_z_unc(s, b, 0.0).unwrap();
        assert_eq!(unc.to_bits(), plain.to_bits(), "{s} {b}");
    }
}

/// Route P: a larger background uncertainty lowers `Z0`.
#[test]
fn uncertainty_lowers_significance() {
    let z_at = |sigma_b: f64| asimov_discovery_z_unc(5.0, 10.0, sigma_b).unwrap();
    let z01 = z_at(0.1);
    let z1 = z_at(1.0);
    let z3 = z_at(3.0);
    let z10 = z_at(10.0);
    assert!(z01 > z1 && z1 > z3 && z3 > z10, "{z01} {z1} {z3} {z10}");
}

/// Route P: `Z0` rises with the signal.
#[test]
fn discovery_rises_with_signal() {
    let b = 3.0_f64;
    let z_at = |s: f64| asimov_discovery_z(s, b).unwrap();
    let z05 = z_at(0.5);
    let z1 = z_at(1.0);
    let z2 = z_at(2.0);
    let z4 = z_at(4.0);
    assert!(z05 < z1 && z1 < z2 && z2 < z4, "{z05} {z1} {z2} {z4}");
}

/// Route P: `s = 1e-12`, `b = 1` keeps the digits of `Z0` (leading term `1e-12`).
#[test]
fn tiny_signal_keeps_digits() {
    let z = asimov_discovery_z(1e-12_f64, 1.0).unwrap();
    sverif_bounds::assert_row("asimov_discovery_z", "1e-12_1.0", 0, z);
    // Retain the original tighter 4-eps check. The first correction is -s/6;
    // the omitted relative term is O(s^2), below epsilon at this input.
    let s = 1e-12_f64;
    let approximation = s * (1.0 - s / 6.0);
    assert!((z - approximation).abs() <= 4.0 * f64::EPSILON * approximation);
}
