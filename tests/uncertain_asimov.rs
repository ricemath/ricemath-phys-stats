//! Tests of the `_u` and `_propagate` forms of the asimov functions: value bits, exact
//! gradient against a central difference of the plain call (a check only, the code uses none),
//! `near_limit` and exact inputs.

use ricemath_phys_stats::asimov::*;
use ricemath_phys_stats::uncertain::Measured;

fn fd2(f: impl Fn(f64, f64) -> f64, s: f64, b: f64) -> [f64; 2] {
    let (hs, hb) = (1e-5 * s.max(1.0), 1e-5 * b.max(1.0));
    [
        (f(s + hs, b) - f(s - hs, b)) / (2.0 * hs),
        (f(s, b + hb) - f(s, b - hb)) / (2.0 * hb),
    ]
}

const POINTS: [(f64, f64); 5] = [
    (10.0, 100.0),
    (0.3, 1.0),
    (5.0, 2.0),
    (100.0, 4.0),
    (1e-3, 7.0),
];

#[test]
fn discovery_and_exclusion_gradients() {
    for (s, b) in POINTS {
        let p = asimov_discovery_z_propagate([s, b], [0.0; 2], None).unwrap();
        let fd = fd2(|s, b| asimov_discovery_z(s, b).unwrap(), s, b);
        for i in 0..2 {
            assert!(
                (p.gradient[i] - fd[i]).abs() <= 1e-6 * fd[i].abs().max(1e-3),
                "{s} {b}"
            );
        }
        assert_eq!(
            p.output.value.to_bits(),
            asimov_discovery_z(s, b).unwrap().to_bits()
        );
        assert_eq!(p.output.std_dev, 0.0);
        let p = asimov_exclusion_z_propagate([s, b], [0.0; 2], None).unwrap();
        let fd = fd2(|s, b| asimov_exclusion_z(s, b).unwrap(), s, b);
        for i in 0..2 {
            assert!(
                (p.gradient[i] - fd[i]).abs() <= 1e-6 * fd[i].abs().max(1e-3),
                "{s} {b}"
            );
        }
    }
}

#[test]
fn unc_gradient_both_branches() {
    for (s, b) in POINTS {
        for sg in [0.5, 3.0] {
            let p = asimov_discovery_z_unc_propagate([s, b, sg], [0.0; 3], None).unwrap();
            let f = |s: f64, b: f64, g: f64| asimov_discovery_z_unc(s, b, g).unwrap();
            let h = 1e-5;
            let fd = [
                (f(s + h * s, b, sg) - f(s - h * s, b, sg)) / (2.0 * h * s),
                (f(s, b + h * b, sg) - f(s, b - h * b, sg)) / (2.0 * h * b),
                (f(s, b, sg + h * sg) - f(s, b, sg - h * sg)) / (2.0 * h * sg),
            ];
            for i in 0..3 {
                assert!(
                    (p.gradient[i] - fd[i]).abs() <= 1e-5 * fd[i].abs().max(1e-3),
                    "{s} {b} {sg} {i}: {} vs {}",
                    p.gradient[i],
                    fd[i]
                );
            }
            assert_eq!(p.output.value.to_bits(), f(s, b, sg).to_bits());
        }
    }
}

#[test]
fn std_dev_matches_linear_sum_and_correlation() {
    let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
    let r = asimov_discovery_z_u(m(10.0, 1.0), m(100.0, 5.0)).unwrap();
    let p = asimov_discovery_z_propagate([10.0_f64, 100.0], [1.0, 5.0], None).unwrap();
    let want = (p.gradient[0].powi(2) + (5.0 * p.gradient[1]).powi(2)).sqrt();
    assert!((r.std_dev - want).abs() < 1e-14);
    let rho = [[1.0, 0.5], [0.5, 1.0]];
    let c = asimov_discovery_z_propagate([10.0_f64, 100.0], [1.0, 5.0], Some(&rho)).unwrap();
    let a = p.gradient[0];
    let b = p.gradient[1] * 5.0;
    assert!((c.output.std_dev - (a * a + b * b + 2.0 * 0.5 * a * b).sqrt()).abs() < 1e-14);
}

#[test]
fn exact_inputs_and_zero_signal() {
    let e = Measured::<f64>::exact;
    assert_eq!(asimov_discovery_z_u(e(0.0), e(4.0)).unwrap().std_dev, 0.0);
    assert_eq!(asimov_exclusion_z_u(e(3.0), e(4.0)).unwrap().std_dev, 0.0);
    assert_eq!(
        asimov_discovery_z_unc_u(e(3.0), e(4.0), e(1.0))
            .unwrap()
            .std_dev,
        0.0
    );
    let z = asimov_discovery_z_unc_u(e(3.0), e(4.0), e(0.0)).unwrap();
    assert_eq!(
        z.value.to_bits(),
        asimov_discovery_z(3.0_f64, 4.0).unwrap().to_bits()
    );
}

#[test]
fn near_limit_for_each_input() {
    let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
    let r = asimov_discovery_z_u(m(1.0, 0.6), m(100.0, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "s");
    let r = asimov_discovery_z_u(m(1.0, 0.0), m(1.0, 0.6)).unwrap();
    assert_eq!(r.warning.unwrap().input, "b");
    let r = asimov_discovery_z_unc_u(m(10.0, 0.0), m(100.0, 0.0), m(1.0, 0.6)).unwrap();
    assert_eq!(r.warning.unwrap().input, "sigma_b");
    let r = asimov_exclusion_z_u(m(10.0, 0.1), m(100.0, 0.1)).unwrap();
    assert!(r.warning.is_none());
}

#[test]
fn errors_and_f32() {
    let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    assert!(asimov_discovery_z_u(m(-1.0, 0.1), m(1.0, 0.1)).is_err());
    assert!(asimov_exclusion_z_u(m(1.0, 0.1), m(0.0, 0.1)).is_err());
    let r = asimov_discovery_z_u(
        Measured::new(10.0_f32, 1.0).unwrap(),
        Measured::exact(100.0_f32),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        asimov_discovery_z(10.0_f32, 100.0).unwrap().to_bits()
    );
}
