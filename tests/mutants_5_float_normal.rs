//! scratch
use ricemath_phys_stats::{normal_cdf, normal_sf};

#[test]
fn scan() {
    let (mut lo, mut hi) = (30.0_f64.to_bits(), 40.0_f64.to_bits());
    while hi - lo > 1 {
        let m = lo + (hi - lo) / 2;
        if normal_sf(f64::from_bits(m)).unwrap() >= f64::MIN_POSITIVE {
            lo = m
        } else {
            hi = m
        }
    }
    for b in lo - 5000..lo + 5000 {
        let a = f64::from_bits(b);
        let s = normal_sf(a).unwrap();
        let c = normal_cdf(-a).unwrap();
        if s == f64::MIN_POSITIVE || c == f64::MIN_POSITIVE {
            println!("f64 hit a={a:e} s={s:e} c={c:e}");
        }
    }
    println!(
        "f64 crossing {:e} sf {:e} next {:e}",
        f64::from_bits(lo),
        normal_sf(f64::from_bits(lo)).unwrap(),
        normal_sf(f64::from_bits(lo + 1)).unwrap()
    );
    for b in 12.0_f32.to_bits()..14.0_f32.to_bits() {
        let a = f32::from_bits(b);
        let s = normal_sf(a).unwrap();
        let c = normal_cdf(-a).unwrap();
        if s == f32::MIN_POSITIVE || c == f32::MIN_POSITIVE {
            println!("f32 hit a={a:e} s={s:e} c={c:e}");
        }
    }
}
