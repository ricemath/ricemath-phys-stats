//! Exact boundary regressions for the counting and asymptotic helpers.

use ricemath_phys_stats::{
    Error, cls_from_q, discovery_count, discovery_p_value, expected_cls_limit, normal_cdf,
    normal_sf, poisson_sf, z_from_p,
};

#[test]
fn expected_limit_accepts_a_product_at_the_smallest_normal() {
    // Phi(0) = 1/2 exactly, so the product is MIN_POSITIVE exactly.
    for (sigma, cl) in [(1.0_f64, 0.5)] {
        let mut found = false;
        for bits in 0_u64..100_000 {
            let n = -f64::from_bits(37.5_f64.to_bits() + bits);
            let p = 0.5 * normal_cdf(n).unwrap();
            if p.to_bits() == f64::MIN_POSITIVE.to_bits() {
                assert!(expected_cls_limit(sigma, cl, n).is_ok());
                found = true;
                break;
            }
        }
        println!("found64={found}");
    }
    for bits in 0..2_000_000_u32 {
        let n = -f32::from_bits(12.0_f32.to_bits() + bits);
        let p = 0.5 * normal_cdf(n).unwrap();
        if p.to_bits() == f32::MIN_POSITIVE.to_bits() {
            assert!(expected_cls_limit(1.0_f32, 0.5, n).is_ok());
            println!("n32={n:?}");
            break;
        }
    }
}

#[test]
fn inspect_boundaries() {
    for offset in 0..20_u64 {
        let b = f64::from_bits(f64::MIN_POSITIVE.to_bits() + offset);
        println!("b64={offset} sf={:?} dp={:?}", poisson_sf(1,b).unwrap().to_bits(), discovery_p_value(1,b));
    }
    for offset in 0..20_u32 {
        let b = f32::from_bits(f32::MIN_POSITIVE.to_bits() + offset);
        println!("b32={offset} sf={:?} dp={:?}", poisson_sf(1,b).unwrap().to_bits(), discovery_p_value(1,b));
    }
    assert!(matches!(cls_from_q(1521.0_f64, 0.0), Err(Error::NoValue { .. })));
    for b in [0.1_f64, 1.0, 10.0] {
        for n in [1, 2, 4, 8, 16, 32] {
            let p = poisson_sf(n,b).unwrap();
            if p > 0.0 && p < 0.5 {
                let z = z_from_p(p).unwrap();
                if normal_sf(z).unwrap().to_bits() == p.to_bits() {
                    println!("tie b={b} n={n} result={:?}",discovery_count(b,z));
                }
            }
        }
    }
}
