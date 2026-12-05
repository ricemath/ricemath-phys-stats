//! Boundary regressions using exact identities and adjacent floating-point inputs.

use ricemath_phys_stats::{
    Error, cls_from_q, discovery_count, discovery_p_value, expected_cls_limit, normal_cdf,
    normal_sf, poisson_cdf, poisson_sf, z_from_p,
};

#[test]
fn cls_rejects_a_nonzero_subnormal_denominator() {
    for q in [1444.0_f64, 1450.0] {
        assert!(normal_sf(q.sqrt()).unwrap() > 0.0);
        assert!(normal_sf(q.sqrt()).unwrap() < f64::MIN_POSITIVE);
        assert!(matches!(cls_from_q(q, 0.0), Err(Error::NoValue { .. })));
    }
    assert!(normal_sf(14.0_f32).unwrap() > 0.0);
    assert!(matches!(cls_from_q(196.0_f32, 0.0), Err(Error::NoValue { .. })));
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
fn inspect_boundaries() {
    let n = -37.5_f64;
    let c = normal_cdf(n).unwrap();
    let cl = 1.0 - f64::MIN_POSITIVE / c;
    for bits in cl.to_bits()-5..=cl.to_bits()+5 {
        let cl = f64::from_bits(bits);
        let p = (1.0-cl)*c;
        if p.to_bits() == f64::MIN_POSITIVE.to_bits() {
            println!("expected64 n={n:?} cl={cl:?} bits={bits} result={:?}",expected_cls_limit(1.0,cl,n));
        }
    }
    let n = -12.9_f32;
    let c = normal_cdf(n).unwrap();
    let cl = 1.0 - f32::MIN_POSITIVE / c;
    for bits in cl.to_bits()-5..=cl.to_bits()+5 {
        let cl = f32::from_bits(bits);
        let p = (1.0-cl)*c;
        if p.to_bits() == f32::MIN_POSITIVE.to_bits() {
            println!("expected32 n={n:?} cl={cl:?} bits={bits} result={:?}",expected_cls_limit(1.0,cl,n));
        }
    }
    for n in 1..2000 {
        let mut lo = 0_u32;
        let mut hi = 1000.0_f32.to_bits();
        while hi-lo>1 {
            let mid=lo+(hi-lo)/2;
            if poisson_sf(n,f32::from_bits(mid)).unwrap() < f32::MIN_POSITIVE { lo=mid; } else { hi=mid; }
        }
        let b=f32::from_bits(hi);
        if poisson_sf(n,b).unwrap().to_bits()==f32::MIN_POSITIVE.to_bits() {
            println!("discovery n={n} b={b:?} bits={hi} result={:?}",discovery_p_value(n,b));
            break;
        }
    }
    for n in 0..2000 {
        let mut lo = 1.0_f32.to_bits();
        let mut hi = 5000.0_f32.to_bits();
        while hi-lo>1 {
            let mid=lo+(hi-lo)/2;
            if poisson_cdf(n,f32::from_bits(mid)).unwrap() >= f32::MIN_POSITIVE { lo=mid; } else { hi=mid; }
        }
        let b=f32::from_bits(lo);
        if poisson_cdf(n,b).unwrap().to_bits()==f32::MIN_POSITIVE.to_bits() {
            println!("background n={n} b={b:?} bits={lo}");
            break;
        }
    }
}
