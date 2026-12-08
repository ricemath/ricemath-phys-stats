//! scratch
use ricemath_phys_stats::{normal_cdf, normal_sf};

fn scan32(lo: f32, hi: f32, f: impl Fn(f32) -> f32, tag: &str) {
    let mut b = lo.to_bits();
    let mut n = 0u64;
    while f32::from_bits(b) <= hi {
        let x = f32::from_bits(b);
        if f(x).to_bits() == f32::MIN_POSITIVE.to_bits() {
            println!("{tag} HIT f32 {x:e} bits {b:#x}");
        }
        b += 1;
        n += 1;
    }
    println!("{tag} scanned {n}");
}

fn scan64(lo: f64, hi: f64, f: impl Fn(f64) -> f64, tag: &str) {
    // bisection for the crossing of the increasing-or-decreasing f around MIN_POSITIVE
    let (mut a, mut b) = (lo, hi);
    let fa_low = f(a) < f64::MIN_POSITIVE;
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if (f(m) < f64::MIN_POSITIVE) == fa_low { a = m } else { b = m }
    }
    let c = a.to_bits();
    let mut hits = 0;
    for d in 0..4_000_000u64 {
        for x in [f64::from_bits(c + d), f64::from_bits(c - d)] {
            if f(x).to_bits() == f64::MIN_POSITIVE.to_bits() {
                println!("{tag} HIT f64 {x:e} bits {:#x}", x.to_bits());
                hits += 1;
            }
        }
    }
    println!("{tag} f64 crossing near {a:e} hits {hits}");
}

#[test]
fn scratch_scan() {
    scan32(12.0, 14.5, |x| normal_cdf(-x).unwrap(), "cdf");
    scan32(100.0, 300.0, |q| normal_sf(q.sqrt()).unwrap(), "lee");
    scan64(30.0, 45.0, |x| normal_cdf(-x).unwrap(), "cdf");
    scan64(900.0, 2000.0, |q| normal_sf(q.sqrt()).unwrap(), "lee");
}
