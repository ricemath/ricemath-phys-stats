//! Tests of the `_u` and `_propagate` forms of the lee functions and `li_ma_z`: value bits,
//! exact gradient against a central difference of the plain call (a check only), `near_limit`,
//! exact inputs and the q = 0 rule.

use ricemath_phys_stats::lee::*;
use ricemath_phys_stats::onoff::*;
use ricemath_phys_stats::uncertain::{Measured, UncertainError};

fn cd(f: impl Fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-6 * x.abs().max(1.0);
    (f(x + h) - f(x - h)) / (2.0 * h)
}

#[test]
fn lee_gradients_match_differences() {
    let x = [9.0_f64, 2.0, 1.5];
    for trials in [false, true] {
        let f = |v: [f64; 3]| {
            if trials {
                trials_factor(v[0], v[1], v[2]).unwrap()
            } else {
                gross_vitells_p_global(v[0], v[1], v[2]).unwrap()
            }
        };
        let p = if trials {
            trials_factor_propagate(x, [0.0; 3], None).unwrap()
        } else {
            gross_vitells_p_global_propagate(x, [0.0; 3], None).unwrap()
        };
        assert_eq!(p.output.value.to_bits(), f(x).to_bits());
        for i in 0..3 {
            let fd = cd(
                |t| {
                    let mut v = x;
                    v[i] = t;
                    f(v)
                },
                x[i],
            );
            assert!(
                (p.gradient[i] - fd).abs() <= 1e-6 * fd.abs().max(1e-9),
                "{trials} {i}"
            );
        }
    }
}

#[test]
fn sidak_gradient_and_edges() {
    let p = sidak_p_global_propagate([0.01_f64, 10.0], [0.0; 2], None).unwrap();
    let a = cd(|t| sidak_p_global(t, 10.0).unwrap(), 0.01);
    let b = cd(|t| sidak_p_global(0.01, t).unwrap(), 10.0);
    assert!((p.gradient[0] - a).abs() < 1e-6 * a);
    assert!((p.gradient[1] - b).abs() < 1e-6 * b);
    let e = sidak_p_global_propagate([1.0_f64, 3.0], [0.1, 0.1], None).unwrap();
    assert_eq!(e.output.value, 1.0);
    assert_eq!(e.output.std_dev, 0.0);
    assert_eq!(e.output.warning.unwrap().input, "p_local");
    let t = Measured::new(1.0_f64, 0.1).unwrap();
    let w = sidak_p_global_u(Measured::exact(0.5), t).unwrap();
    assert_eq!(w.warning.unwrap().input, "trials");
}

#[test]
fn q_zero_rule() {
    let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
    let r = gross_vitells_p_global_u(m(0.0, 0.0), m(2.0, 0.1), m(1.0, 0.1)).unwrap();
    assert!(r.std_dev.is_finite());
    let e = gross_vitells_p_global_u(m(0.0, 0.1), m(2.0, 0.1), m(1.0, 0.1));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    assert!(gross_vitells_p_global_propagate([0.0_f64, 2.0, 1.0], [0.0; 3], None).is_err());
    let w = trials_factor_u(m(0.5, 0.3), m(2.0, 0.0), m(1.0, 0.0)).unwrap();
    assert_eq!(w.warning.unwrap().input, "q");
}

#[test]
fn li_ma_gradient_sign_zero_and_limit() {
    for (non, noff, a) in [
        (20_u32, 30_u32, 0.5_f64),
        (5, 100, 0.2),
        (0, 7, 0.4),
        (9, 0, 1.3),
    ] {
        let p = li_ma_z_propagate(non, noff, [a], [0.0], None).unwrap();
        let fd = cd(|t| li_ma_z(non, noff, t).unwrap(), a);
        assert!(
            (p.gradient[0] - fd).abs() <= 1e-5 * fd.abs(),
            "{non} {noff} {a}"
        );
    }
    // d = 0: Z = 0, the limit slope.
    let p = li_ma_z_propagate(10, 20, [0.5_f64], [0.0], None).unwrap();
    let fd = cd(|t| li_ma_z(10, 20, t).unwrap(), 0.5);
    assert!((p.gradient[0] - fd).abs() < 1e-4);
    let z = li_ma_z_propagate(0, 0, [0.5_f64], [0.1], None).unwrap();
    assert_eq!(z.output.std_dev, 0.0);
    let w = li_ma_z_u(5, 5, Measured::new(0.1_f64, 0.08).unwrap()).unwrap();
    assert_eq!(w.warning.unwrap().input, "alpha");
    assert!(li_ma_z_u(5, 5, Measured::new(-1.0_f64, 0.1).unwrap()).is_err());
}
