//! Boundary tests for `counting`, `fc_poisson`, `poisson`, `normal`, `lee` and `cls`.
//! Each test checks an observable result at a limit; reference values come from relations
//! between public functions or from exact mathematics.

use ricemath_phys_stats::{
    Error, MAX_COUNT, MAX_MEAN, cls_expected_limits, discovery_count, discovery_p_value,
    fc_acceptance, fc_interval, poisson_cdf, poisson_pmf, poisson_sf, trials_factor, z_from_p,
};

fn is_invalid(r: &Result<impl Sized, Error>, who: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if *name == who)
}

#[test]
fn poisson_cdf_and_sf_at_count_equal_to_mean() {
    for n in [1_u32, 2, 3, 7, 10, 50, 300, 1000] {
        let mu = f64::from(n);
        let cdf = poisson_cdf(n, mu).unwrap();
        let sf_next = poisson_sf(n + 1, mu).unwrap();
        assert_eq!(cdf.to_bits(), (1.0 - sf_next).to_bits(), "cdf n={n}");
        let sf = poisson_sf(n, mu).unwrap();
        let cdf_prev = poisson_cdf(n - 1, mu).unwrap();
        assert_eq!(sf.to_bits(), (1.0 - cdf_prev).to_bits(), "sf n={n}");
    }
}

#[test]
fn discovery_p_value_count_limits() {
    assert!(is_invalid(&discovery_p_value(0, 1.0_f64), "n"));
    assert!(discovery_p_value(1, 0.5_f64).is_ok());
    assert!(!is_invalid(&discovery_p_value(MAX_COUNT, 1.0e6_f64), "n"));
    assert!(is_invalid(
        &discovery_p_value(MAX_COUNT + 1, 1.0e6_f64),
        "n"
    ));
}

#[test]
fn discovery_count_past_limit_is_no_value() {
    let r = discovery_count(f64::from(MAX_MEAN), 3.0_f64);
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
    assert_eq!(discovery_count(1.0_f64, 5.0), Ok(10));
}

#[test]
fn fc_acceptance_starts_at_the_higher_ranked_count() {
    // mu = 0.5, b = 0: rank(1) > rank(0), so the interval starts at 1.
    assert_eq!(fc_acceptance(0.5_f64, 0.0, 0.3), Ok([1, 1]));
}

#[test]
fn fc_acceptance_stops_when_the_sum_equals_cl() {
    let cl = poisson_pmf(1, 0.5_f64).unwrap();
    assert_eq!(fc_acceptance(0.5_f64, 0.0, cl), Ok([1, 1]));
}

#[test]
fn fc_acceptance_checks_the_sum_of_mu_and_b() {
    let r = fc_acceptance(f64::from(MAX_MEAN), 1.0_f64, 0.9);
    assert!(is_invalid(&r, "mu"), "{r:?}");
    let r = fc_acceptance(5.0e6_f64, 5.0e6 + 1.0, 0.9);
    assert!(is_invalid(&r, "mu"), "{r:?}");
}

#[test]
fn fc_interval_ratio_at_the_limit_is_allowed() {
    // mu_max / step = 1e6 exactly: the step check passes; the sum check fails at k = 1.
    let r = fc_interval(0, f64::from(MAX_MEAN), 0.9_f64, 1.0, 1.0e6);
    assert!(is_invalid(&r, "mu"), "{r:?}");
    let r = fc_interval(0, 0.0_f64, 0.9_f64, 1.0, 1.0e6 + 1.0);
    assert!(is_invalid(&r, "step"), "{r:?}");
}

#[test]
fn fc_interval_scans_the_grid_value_equal_to_mu_max() {
    // mu = 3 does not hold n = 0, so the grid value at mu_max ends the interval at 2.
    let r = fc_interval(0, 0.0_f64, 0.9_f64, 1.0, 3.0).unwrap();
    assert_eq!(r[0].to_bits(), 0);
    assert_eq!(r[1].to_bits(), 2.0_f64.to_bits());
}

#[test]
fn z_from_p_at_one_half_is_positive_zero() {
    assert_eq!(z_from_p(0.5_f64).unwrap().to_bits(), 0);
    assert_eq!(z_from_p(0.5_f32).unwrap().to_bits(), 0);
}

#[test]
fn z_from_p_accepts_the_smallest_normal_value() {
    assert!(z_from_p(f64::MIN_POSITIVE).is_ok());
    assert!(z_from_p(f32::MIN_POSITIVE).is_ok());
}

#[test]
fn trials_factor_subnormal_local_tail_is_no_value() {
    // Q(38) is below the smallest normal f64.
    let r = trials_factor(1444.0_f64, 0.0, 0.0);
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}

#[test]
fn cls_expected_limits_median_count_at_an_exact_quantile() {
    let b = core::f64::consts::LN_2;
    // exp(-ln 2) is the 0.5 quantile exactly when these bits are equal.
    if poisson_cdf(0, b).unwrap().to_bits() == 0.5_f64.to_bits() {
        let l = cls_expected_limits(b, 0.9).unwrap();
        // the median count is 0, so the limit solves exp(-s) = 0.1 (n = 0): s = ln 10.
        assert!((l[2] - core::f64::consts::LN_10).abs() < 1e-12, "{l:?}");
    }
}
