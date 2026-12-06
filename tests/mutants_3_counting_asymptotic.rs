//! Boundary regressions using exact identities and adjacent floating-point inputs.

use ricemath_phys_stats::{
    Error, cls_from_q, discovery_count, discovery_p_value, expected_cls_limit, normal_cdf,
    normal_sf, poisson_sf, z_from_p,
};

#[test]
fn cls_rejects_a_nonzero_subnormal_denominator() {
    for q in [1444.0_f64, 1450.0] {
        assert!(normal_sf(q.sqrt()).unwrap() > 0.0);
        assert!(normal_sf(q.sqrt()).unwrap() < f64::MIN_POSITIVE);
        assert!(matches!(cls_from_q(q, 0.0), Err(Error::NoValue { .. })));
    }
    assert!(normal_sf(14.0_f32).unwrap() > 0.0);
    assert!(matches!(
        cls_from_q(196.0_f32, 0.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn discovery_accepts_an_exact_tail_tie_at_the_first_count() {
    let b = 0.1_f64;
    let p = poisson_sf(1, b).unwrap();
    let z = z_from_p(p).unwrap();
    assert_eq!(normal_sf(z).unwrap().to_bits(), p.to_bits());
    assert_eq!(discovery_count(b, z), Ok(1));
}

#[test]
fn expected_limit_accepts_the_smallest_normal_product() {
    // Choose cl from the exact boundary, then verify the rounded product is exact.
    let n = -37.5_f64;
    let c = normal_cdf(n).unwrap();
    let cl = 1.0 - f64::MIN_POSITIVE / c;
    assert_eq!(((1.0 - cl) * c).to_bits(), f64::MIN_POSITIVE.to_bits());
    assert!(expected_cls_limit(1.0, cl, n).is_ok());
    let n = -12.9_f32;
    let c = normal_cdf(n).unwrap();
    let cl = 1.0 - f32::MIN_POSITIVE / c;
    assert_eq!(((1.0 - cl) * c).to_bits(), f32::MIN_POSITIVE.to_bits());
    assert!(expected_cls_limit(1.0, cl, n).is_ok());
}

#[test]
fn discovery_accepts_the_smallest_normal_tail() {
    let b = f32::from_bits(1_030_911_162);
    let p = poisson_sf(18, b).unwrap();
    assert_eq!(p.to_bits(), f32::MIN_POSITIVE.to_bits());
    let [actual, z] = discovery_p_value(18, b).unwrap();
    assert_eq!(actual.to_bits(), p.to_bits());
    assert_eq!(z.to_bits(), z_from_p(p).unwrap().to_bits());
}

#[test]
fn discovery_reports_the_doubling_bound_failure() {
    // At the mean the upper tail is above 1/2; doubling 524288 passes MAX_COUNT.
    // This records the current status, even though a larger valid count exists.
    assert!(poisson_sf(524_288, 524_288.0_f64).unwrap() > 0.5);
    assert!(poisson_sf(600_000, 524_288.0_f64).unwrap() < 0.5);
    assert!(matches!(
        discovery_count(524_288.0_f64, f64::MIN_POSITIVE),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn normal_tail_jumps_over_the_smallest_normal_value() {
    // CLs denominators use this same tail at a representable argument. The two
    // adjacent inputs straddle MIN_POSITIVE, so changing < to <= adds no case.
    let (mut lo, mut hi) = (0_u64, 64.0_f64.to_bits());
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if normal_sf(f64::from_bits(mid)).unwrap() > f64::MIN_POSITIVE {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    assert!(normal_sf(f64::from_bits(lo)).unwrap() > f64::MIN_POSITIVE);
    assert!(normal_sf(f64::from_bits(hi)).unwrap() < f64::MIN_POSITIVE);
    let (mut lo, mut hi) = (0_u32, 64.0_f32.to_bits());
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if normal_sf(f32::from_bits(mid)).unwrap() > f32::MIN_POSITIVE {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    assert!(normal_sf(f32::from_bits(lo)).unwrap() > f32::MIN_POSITIVE);
    assert!(normal_sf(f32::from_bits(hi)).unwrap() < f32::MIN_POSITIVE);
}
