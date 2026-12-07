//! scratch
use ricemath_phys_stats::{normal_sf, poisson_sf};

fn next_up64(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}

#[test]
fn scan() {
    // f64: find x with normal_sf(x) == MIN_POSITIVE
    let (mut lo, mut hi) = (30.0_f64, 40.0_f64);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if normal_sf(mid).unwrap() > f64::MIN_POSITIVE { lo = mid } else { hi = mid }
    }
    let mut x = f64::from_bits(lo.to_bits() - 3000);
    let mut hits64 = 0;
    for _ in 0..6000 {
        if normal_sf(x).unwrap() == f64::MIN_POSITIVE { hits64 += 1; println!("f64 hit {x:e}"); }
        x = next_up64(x);
    }
    let (mut lo, mut hi) = (5.0_f32, 20.0_f32);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if normal_sf(mid).unwrap() > f32::MIN_POSITIVE { lo = mid } else { hi = mid }
    }
    let mut x = f32::from_bits(lo.to_bits() - 3000);
    let mut hits32 = 0;
    for _ in 0..6000 {
        if normal_sf(x).unwrap() == f32::MIN_POSITIVE { hits32 += 1; println!("f32 hit {x:e}"); }
        x = f32::from_bits(x.to_bits() + 1);
    }
    // discovery: b with poisson_sf(1,b) == normal_sf(z)
    let p0 = normal_sf(1.25_f64).unwrap();
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if poisson_sf(1, mid).unwrap() < p0 { lo = mid } else { hi = mid }
    }
    let mut b = f64::from_bits(lo.to_bits() - 10000);
    let mut found = 0;
    for _ in 0..20000 {
        if poisson_sf(1, b).unwrap() == p0 { found += 1; if found < 3 { println!("b hit {b:e}"); } }
        b = next_up64(b);
    }
    println!("hits64 {hits64} hits32 {hits32} found {found}");
}
