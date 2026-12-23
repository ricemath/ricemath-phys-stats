//! Given / When / Then tests of the uncertain forms of `onoff_q`, `onoff_profile_b`, `cls_values`,
//! `cls_upper_limit`, `cls_expected_limits`, `discovery_p_value`, `lr_discovery_z` and
//! `fc_interval`: value bits, `near_limit`, seams (corner and jump), errors, f32 and fixed-seed
//! Monte Carlo (one run with correlated inputs).

use ricemath_phys_stats::cls::*;
use ricemath_phys_stats::counting::*;
use ricemath_phys_stats::fc_poisson::*;
use ricemath_phys_stats::onoff::*;
use ricemath_phys_stats::uncertain::{Measured, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

/// Fixed-seed generator and Box-Muller: a pair of standard normals.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn pair(&mut self) -> (f64, f64) {
        let r = (-2.0 * self.unit().ln()).sqrt();
        let a = core::f64::consts::TAU * self.unit();
        (r * a.cos(), r * a.sin())
    }
}

/// Standard deviation of `f` over `n` samples of two inputs with correlation `rho`.
fn mc(f: impl Fn(f64, f64) -> f64, x: [f64; 2], u: [f64; 2], rho: f64) -> f64 {
    let mut g = Rng(0x1234_5678_9abc_def0);
    let n = 20_000_u32;
    let v: Vec<f64> = (0..n)
        .map(|_| {
            let (a, c) = g.pair();
            let b = rho * a + (1.0 - rho * rho).sqrt() * c;
            f(x[0] + u[0] * a, x[1] + u[1] * b)
        })
        .collect();
    let mean = v.iter().sum::<f64>() / f64::from(n);
    (v.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / f64::from(n)).sqrt()
}

#[test]
fn given_points_when_u_runs_then_value_bits_equal_plain_and_exact_gives_zero() {
    let (t, s) = (m(2.0, 0.1), m(3.0, 0.3));
    assert_eq!(
        onoff_q_u(10, 20, t, s).unwrap().value.to_bits(),
        onoff_q(10, 20, 2.0_f64, 3.0).unwrap().to_bits()
    );
    assert_eq!(
        onoff_profile_b_u(10, 20, t, s).unwrap().value.to_bits(),
        onoff_profile_b(10, 20, 2.0_f64, 3.0).unwrap().to_bits()
    );
    let (sg, b) = (m(3.0, 0.3), m(4.0, 0.4));
    let r = cls_values_u(5, sg, b).unwrap();
    let p = cls_values(5, 3.0_f64, 4.0).unwrap();
    for i in 0..3 {
        assert_eq!(r[i].unwrap().value.to_bits(), p[i].to_bits());
    }
    let cl = m(0.95, 0.01);
    assert_eq!(
        cls_upper_limit_u(3, m(2.0, 0.2), cl)
            .unwrap()
            .value
            .to_bits(),
        cls_upper_limit(3, 2.0_f64, 0.95).unwrap().to_bits()
    );
    let e = cls_expected_limits_u(m(5.0, 0.0), cl).unwrap();
    let pe = cls_expected_limits(5.0_f64, 0.95).unwrap();
    for i in 0..5 {
        assert_eq!(e[i].unwrap().value.to_bits(), pe[i].to_bits());
    }
    let d = discovery_p_value_u(12, m(4.0, 0.4)).unwrap();
    let pd = discovery_p_value(12, 4.0_f64).unwrap();
    assert_eq!(d[0].unwrap().value.to_bits(), pd[0].to_bits());
    assert_eq!(d[1].unwrap().value.to_bits(), pd[1].to_bits());
    assert_eq!(
        lr_discovery_z_u(12, m(4.0, 0.4)).unwrap().value.to_bits(),
        lr_discovery_z(12, 4.0_f64).unwrap().to_bits()
    );
    let ex = Measured::<f64>::exact;
    assert_eq!(onoff_q_u(10, 20, ex(2.0), ex(3.0)).unwrap().std_dev, 0.0);
    assert_eq!(lr_discovery_z_u(12, ex(4.0)).unwrap().std_dev, 0.0);
    assert_eq!(
        cls_upper_limit_u(3, ex(2.0), ex(0.95)).unwrap().std_dev,
        0.0
    );
    let f = fc_interval_u(3, ex(1.0), ex(0.9), ex(0.05), ex(12.0)).unwrap();
    let pf = fc_interval(3, 1.0_f64, 0.9, 0.05, 12.0).unwrap();
    assert_eq!(f[0].unwrap().value.to_bits(), pf[0].to_bits());
    assert_eq!(f[1].unwrap().value.to_bits(), pf[1].to_bits());
}

#[test]
fn given_f32_inputs_when_u_runs_then_value_bits_equal_plain_f32() {
    let (t, s) = (
        Measured::new(2.0_f32, 0.1).unwrap(),
        Measured::new(3.0_f32, 0.3).unwrap(),
    );
    assert_eq!(
        onoff_q_u(10, 20, t, s).unwrap().value.to_bits(),
        onoff_q(10, 20, 2.0_f32, 3.0).unwrap().to_bits()
    );
    let b = Measured::new(4.0_f32, 0.4).unwrap();
    assert_eq!(
        lr_discovery_z_u(12, b).unwrap().value.to_bits(),
        lr_discovery_z(12, 4.0_f32).unwrap().to_bits()
    );
}

#[test]
fn given_inputs_near_their_range_when_u_runs_then_near_limit_names_the_input() {
    let w = |r: Option<ricemath_phys_stats::uncertain::Warning>| r.map(|w| (w.kind, w.input));
    let near = |i| Some((WarningKind::NearLimit, i));
    assert_eq!(
        w(onoff_q_u(10, 20, m(0.1, 0.1), m(3.0, 0.1)).unwrap().warning),
        near("tau")
    );
    assert_eq!(
        w(onoff_q_u(10, 20, m(2.0, 0.1), m(0.1, 0.1)).unwrap().warning),
        near("s")
    );
    assert_eq!(
        w(onoff_profile_b_u(10, 20, m(2.0, 0.1), m(3.0, 0.1))
            .unwrap()
            .warning),
        None
    );
    assert_eq!(
        w(cls_values_u(5, m(0.1, 0.1), m(4.0, 0.1)).unwrap()[2]
            .unwrap()
            .warning),
        near("s")
    );
    assert_eq!(
        w(cls_upper_limit_u(3, m(0.1, 0.1), m(0.9, 0.01))
            .unwrap()
            .warning),
        near("b")
    );
    assert_eq!(
        w(cls_upper_limit_u(3, m(2.0, 0.1), m(0.99, 0.01))
            .unwrap()
            .warning),
        near("cl")
    );
    assert_eq!(
        w(discovery_p_value_u(12, m(0.1, 0.1)).unwrap()[0]
            .unwrap()
            .warning),
        near("b")
    );
    assert_eq!(
        w(lr_discovery_z_u(12, m(0.1, 0.1)).unwrap().warning),
        near("b")
    );
    assert_eq!(w(lr_discovery_z_u(12, m(4.0, 0.1)).unwrap().warning), None);
}

#[test]
fn given_bad_inputs_when_u_runs_then_errors_name_the_problem() {
    assert!(matches!(
        onoff_q_propagate(1, 1, [1.0, 1.0], [f64::NAN, 0.0], None),
        Err(UncertainError::BadStdDev { input: "tau" })
    ));
    assert!(matches!(
        cls_upper_limit_propagate(1, [1.0, 0.9], [0.0, -1.0], None),
        Err(UncertainError::BadStdDev { input: "cl" })
    ));
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        lr_discovery_z_u(1, Measured::exact(0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        cls_values_propagate(1, [1.0, 1.0], [0.1, 0.1], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn given_n_off_zero_seam_when_u_runs_then_corner_is_near_limit_and_matches_monte_carlo() {
    // n_on = 10, n_off = 0, tau = 1: the root changes side at s = 5.
    let f = |t: f64, s: f64| onoff_q(10, 0, t, s).unwrap();
    let r = onoff_q_u(10, 0, m(1.0, 0.05), m(5.0, 0.1)).unwrap();
    assert_eq!(r.warning.unwrap().input, "s");
    let sd = mc(f, [1.0, 5.0], [0.05, 0.1], 0.0);
    assert!(r.std_dev >= 0.99 * sd, "{} {}", r.std_dev, sd);
    let r = onoff_profile_b_u(10, 0, m(1.0, 0.05), m(5.0, 0.1)).unwrap();
    assert!(r.warning.is_some());
    let g = |t: f64, s: f64| onoff_profile_b(10, 0, t, s).unwrap();
    assert!(r.std_dev >= 0.99 * mc(g, [1.0, 5.0], [0.05, 0.1], 0.0));
    // From both sides far from the seam there is no warning.
    assert!(
        onoff_q_u(10, 0, m(1.0, 0.05), m(2.0, 0.1))
            .unwrap()
            .warning
            .is_none()
    );
    assert!(
        onoff_q_u(10, 0, m(1.0, 0.05), m(8.0, 0.1))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn given_quantile_seam_when_u_runs_then_jump_is_unavailable_and_far_points_are_normal() {
    // The median band has count 3 while CDF(3; b) >= 1/2: bisect for that seam in b.
    let (mut lo, mut hi) = (3.0_f64, 4.5_f64);
    for _ in 0..60 {
        let mid = f64::midpoint(lo, hi);
        if ricemath_phys_stats::poisson::poisson_cdf(3, mid).unwrap() >= 0.5 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let r = cls_expected_limits_u(m(lo - 0.01, 0.05), m(0.95, 0.0)).unwrap();
    assert!(r[2].is_err(), "median band must be a jump: {:?}", r[2]);
    assert!(r[2].unwrap_err().reason.contains("jump"));
    let r = cls_expected_limits_u(m(lo - 0.01, 1e-9), m(0.95, 0.0)).unwrap();
    assert!(r.iter().all(Result::is_ok));
    let far = cls_expected_limits_u(m(lo - 0.5, 0.01), m(0.95, 0.0)).unwrap();
    assert!(far[2].unwrap().warning.is_none());
    assert!(far[2].unwrap().std_dev > 0.0);
}

#[test]
fn given_grid_ends_when_fc_u_runs_then_moving_end_is_unavailable_and_still_end_has_zero_std_dev() {
    let ex = Measured::<f64>::exact;
    let still = fc_interval_u(3, m(1.0, 1e-12), ex(0.9), ex(0.05), ex(12.0)).unwrap();
    assert_eq!(still[0].unwrap().std_dev, 0.0);
    assert_eq!(still[1].unwrap().std_dev, 0.0);
    let p = fc_interval_propagate(3, [1.0, 0.9, 0.05, 12.0], [2.0, 0.0, 0.0, 0.0], None).unwrap();
    assert!(p.iter().any(Result::is_err));
    let p = fc_interval_propagate(3, [1.0, 0.9, 0.05, 12.0], [0.0; 4], None).unwrap();
    assert_eq!(p[0].unwrap().gradient, [0.0; 4]);
}

#[test]
fn given_fixed_seed_samples_when_u_runs_then_std_dev_is_close_to_monte_carlo() {
    let x = [2.0, 3.0];
    let r = onoff_q_propagate(10, 20, x, [0.05, 0.1], Some(&[[1.0, 0.6], [0.6, 1.0]])).unwrap();
    let sd = mc(|t, s| onoff_q(10, 20, t, s).unwrap(), x, [0.05, 0.1], 0.6);
    assert!(
        (r.output.std_dev - sd).abs() <= 0.05 * sd,
        "q {} {}",
        r.output.std_dev,
        sd
    );
    let r = cls_upper_limit_u(3, m(2.0, 0.2), m(0.95, 0.005)).unwrap();
    let sd = mc(
        |b, c| cls_upper_limit(3, b, c).unwrap(),
        [2.0, 0.95],
        [0.2, 0.005],
        0.0,
    );
    assert!(
        (r.std_dev - sd).abs() <= 0.05 * sd,
        "cls_up {} {}",
        r.std_dev,
        sd
    );
    let r = cls_values_u(5, m(3.0, 0.3), m(4.0, 0.4)).unwrap()[2].unwrap();
    let sd = mc(
        |s, b| cls_values(5, s, b).unwrap()[2],
        [3.0, 4.0],
        [0.3, 0.4],
        0.0,
    );
    assert!(
        (r.std_dev - sd).abs() <= 0.05 * sd,
        "cls {} {}",
        r.std_dev,
        sd
    );
    let r = lr_discovery_z_u(12, m(4.0, 0.4)).unwrap();
    let sd = mc(
        |b, _| lr_discovery_z(12, b).unwrap(),
        [4.0, 0.0],
        [0.4, 0.0],
        0.0,
    );
    assert!(
        (r.std_dev - sd).abs() <= 0.05 * sd,
        "lr {} {}",
        r.std_dev,
        sd
    );
    let r = discovery_p_value_u(12, m(4.0, 0.4)).unwrap()[1].unwrap();
    let sd = mc(
        |b, _| discovery_p_value(12, b).unwrap()[1],
        [4.0, 0.0],
        [0.4, 0.0],
        0.0,
    );
    assert!(
        (r.std_dev - sd).abs() <= 0.05 * sd,
        "p {} {}",
        r.std_dev,
        sd
    );
}
