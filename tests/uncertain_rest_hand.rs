//! Given independent measured exposures or bin signals, propagation preserves plain bits.
use ricemath_phys_stats::{RatioMethod, cash, count_ratio, uncertain::Measured};
fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
#[test]
fn ratios_match_analytic_derivatives_and_plain_bits() {
    let (lo, hi) = count_ratio::count_ratio_interval_u(
        5,
        12,
        m(2.0, 0.006),
        m(3.0, 0.012),
        0.9,
        RatioMethod::Exact,
    )
    .unwrap();
    let (a, b) =
        count_ratio::count_ratio_interval(5, 12, 2.0_f64, 3.0, 0.9, RatioMethod::Exact).unwrap();
    let relative = libm::hypot(0.003, 0.004);
    for (r, v) in [(lo, a), (hi.unwrap(), b.unwrap())] {
        assert_eq!(r.value.to_bits(), v.to_bits());
        assert!((r.std_dev - v * relative).abs() <= 1e-6 * r.std_dev);
    }
    let h = count_ratio::hardness_ratio_interval_u(
        5,
        12,
        m(2.0, 0.006),
        m(3.0, 0.012),
        0.9,
        RatioMethod::Exact,
    )
    .unwrap();
    let plain =
        count_ratio::hardness_ratio_interval(5, 12, 2.0_f64, 3.0, 0.9, RatioMethod::Exact).unwrap();
    for ((r, v), ratio) in h.into_iter().zip(plain).zip([a, b.unwrap()]) {
        assert_eq!(r.value.to_bits(), v.to_bits());
        let expected = 2.0 * ratio / (1.0 + ratio).powi(2) * relative;
        assert!((r.std_dev - expected).abs() <= 1e-6 * expected);
    }
}
#[test]
fn absent_ratio_limit_stays_absent_and_hardness_endpoint_is_exact() {
    let (_, hi) = count_ratio::count_ratio_interval_u(
        5,
        0,
        m(2.0, 0.006),
        m(3.0, 0.012),
        0.9,
        RatioMethod::Exact,
    )
    .unwrap();
    assert!(hi.is_none());
    let h = count_ratio::hardness_ratio_interval_u(
        5,
        0,
        m(2.0, 0.006),
        m(3.0, 0.012),
        0.9,
        RatioMethod::Exact,
    )
    .unwrap();
    assert_eq!(h[1].value.to_bits(), 1.0_f64.to_bits());
    assert_eq!(h[1].std_dev.to_bits(), 0.0_f64.to_bits());
}
#[test]
fn wstat_matches_envelope_derivatives_and_plain_bits() {
    let mut work = [0.0; 2];
    let signals = [m(3.0, 0.009), m(1.0, 0.003)];
    let r = cash::wstat_u(&[10, 3], &[20, 4], m(2.0, 0.006), &signals, &mut work).unwrap();
    assert_eq!(
        r.value.to_bits(),
        cash::wstat(&[10, 3], &[20, 4], 2.0_f64, &[3.0, 1.0])
            .unwrap()
            .to_bits()
    );
    let mut variance = 0.0;
    let mut gt = 0.0;
    for (on, off, s, sd) in [(10, 20, 3.0, 0.009), (3, 4, 1.0, 0.003)] {
        let b = ricemath_phys_stats::onoff_profile_b(on, off, 2.0, s).unwrap();
        let gs = 2.0 * (1.0 - f64::from(on) / (s + b));
        gt += 2.0 * (b - f64::from(off) / 2.0);
        variance += (gs * sd).powi(2);
    }
    let expected = libm::sqrt(variance + (gt * 0.006).powi(2));
    assert!((r.std_dev - expected).abs() <= 1e-6 * expected);
    assert!(cash::wstat_u(&[1], &[2], m(2.0, 0.0), &[m(1.0, 0.0)], &mut []).is_err());
}
