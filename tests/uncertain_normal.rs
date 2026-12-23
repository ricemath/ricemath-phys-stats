//! Tests of the uncertain forms of the normal module (Given / When / Then in the test names).

use ricemath_phys_stats::normal::{
    normal_cdf, normal_cdf_u, normal_sf, normal_sf_propagate, normal_sf_u, z_from_p,
    z_from_p_propagate, z_from_p_u,
};
use ricemath_phys_stats::uncertain::{Measured, UncertainError, WarningKind};

fn pdf(z: f64) -> f64 {
    (-0.5 * z * z).exp() / core::f64::consts::TAU.sqrt()
}

#[test]
fn given_points_when_u_runs_then_value_bits_equal_plain_and_exact_gives_zero() {
    for z in [-6.0_f64, -1.0, 0.0, 0.3, 2.0, 5.0, 30.0] {
        let r = normal_sf_u(Measured::exact(z)).unwrap();
        assert_eq!(r.value.to_bits(), normal_sf(z).unwrap().to_bits());
        assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
        let c = normal_cdf_u(Measured::new(z, 0.2).unwrap()).unwrap();
        assert_eq!(c.value.to_bits(), normal_cdf(z).unwrap().to_bits());
    }
    for z in [-3.0_f32, 0.0, 2.0, 3.0] {
        let r = normal_sf_u(Measured::new(z, 0.1).unwrap()).unwrap();
        assert_eq!(r.value.to_bits(), normal_sf(z).unwrap().to_bits());
        assert!(r.std_dev.is_finite() && r.std_dev >= 0.0);
    }
    for p in [1e-10_f64, 0.01, 0.5, 0.9] {
        let r = z_from_p_u(Measured::exact(p)).unwrap();
        assert_eq!(r.value.to_bits(), z_from_p(p).unwrap().to_bits());
        assert_eq!(r.std_dev, 0.0);
    }
}

#[test]
fn given_analytic_slopes_when_u_runs_then_std_dev_is_slope_times_sigma() {
    for (z, s) in [(0.0_f64, 1.0), (2.0, 0.1), (-3.5, 0.5), (5.0, 0.01)] {
        let r = normal_sf_u(Measured::new(z, s).unwrap()).unwrap();
        assert!((r.std_dev - pdf(z) * s).abs() <= 1e-15 * pdf(z) * s + 1e-300);
        assert!(r.warning.is_none());
    }
    for (p, s) in [(0.5_f64, 0.01), (1e-7, 1e-9), (0.2, 0.05)] {
        let z = z_from_p(p).unwrap();
        let r = z_from_p_u(Measured::new(p, s).unwrap()).unwrap();
        let want = s / pdf(z);
        assert!(
            (r.std_dev - want).abs() <= 1e-9 * want,
            "{p}: {} {want}",
            r.std_dev
        );
    }
}

#[test]
fn given_p_near_edge_when_u_runs_then_warning_names_p_and_result_is_full() {
    let r = z_from_p_u(Measured::new(0.99_f64, 0.01).unwrap()).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "p"));
    assert_eq!(w.to_string(), "near_limit: p");
    assert_eq!(r.value.to_bits(), z_from_p(0.99_f64).unwrap().to_bits());
    assert!(r.std_dev.is_finite() && r.std_dev > 0.0);
    // Nominal value outside the range is an error, as in the plain call.
    assert!(matches!(
        z_from_p_u(Measured::new(1.0_f64, 0.01).unwrap()),
        Err(UncertainError::Plain(_))
    ));
    assert!(z_from_p_u(Measured::new(f64::NAN, 0.0).unwrap()).is_err());
}

#[test]
fn given_huge_slope_when_std_dev_overflows_then_error_not_infinity() {
    let r = z_from_p_u(Measured::new(1e-300_f64, f64::MAX).unwrap());
    match r {
        Ok(v) => assert!(v.std_dev.is_finite()),
        Err(e) => assert!(matches!(e, UncertainError::Unavailable(_))),
    }
}

#[test]
fn given_bad_inputs_when_called_then_errors_name_std_dev_and_matrix() {
    for s in [-1.0_f64, f64::INFINITY, f64::NAN] {
        let e = Measured::new(1.0_f64, s).unwrap_err();
        assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
        let e = normal_sf_propagate([1.0_f64], [s], None).unwrap_err();
        assert_eq!(
            e.to_string(),
            "std_dev of input `z` is negative, infinite or NaN"
        );
    }
    for m in [[[0.5_f64]], [[f64::NAN]]] {
        let e = normal_sf_propagate([1.0_f64], [0.1], Some(&m)).unwrap_err();
        assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    }
    assert!(normal_sf_propagate([1.0_f64], [0.1], Some(&[[1.0]])).is_ok());
}

#[test]
fn given_exact_input_when_propagate_runs_then_gradient_is_full() {
    let p = normal_sf_propagate([1.0_f64], [0.0], None).unwrap();
    assert_eq!(p.output.std_dev, 0.0);
    assert!((p.gradient[0] + pdf(1.0)).abs() < 1e-16);
    let q = z_from_p_propagate([0.3_f64], [0.0], None).unwrap();
    let z = z_from_p(0.3_f64).unwrap();
    assert!((q.gradient[0] + 1.0 / pdf(z)).abs() < 1e-12);
}

#[test]
fn given_seeded_monte_carlo_when_compared_then_std_dev_agrees() {
    // Fixed-seed xorshift + Box-Muller through the plain function.
    let mut s = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        f64::from(u32::try_from(s >> 32).unwrap()) / 4_294_967_296.0
    };
    let (z0, sd, n) = (1.5_f64, 0.05, 20_000_u32);
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let (a, b) = (next().max(1e-300), next());
        let g = (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos();
        let v = normal_sf(z0 + sd * g).unwrap();
        sum += v;
        sum2 += v * v;
    }
    let mean = sum / f64::from(n);
    let mc = (sum2 / f64::from(n) - mean * mean).sqrt();
    let r = normal_sf_u(Measured::new(z0, sd).unwrap()).unwrap();
    assert!((r.std_dev / mc - 1.0).abs() < 0.03, "{} {mc}", r.std_dev);
}
