//! Tests of the uncertain forms of the poisson and limits modules (Given / When / Then in names).

use ricemath_phys_stats::limits::{
    central_interval, central_interval_propagate, central_interval_u, lower_limit,
    lower_limit_propagate, lower_limit_u, upper_limit, upper_limit_propagate, upper_limit_u,
};
use ricemath_phys_stats::poisson::{
    poisson_cdf, poisson_cdf_propagate, poisson_cdf_u, poisson_pmf, poisson_pmf_propagate,
    poisson_pmf_u, poisson_sf, poisson_sf_propagate, poisson_sf_u,
};
use ricemath_phys_stats::uncertain::{Measured, UncertainError, WarningKind};

/// Central difference of `f` at `x` (a check of the exact derivative, never used by the library).
fn slope(f: impl Fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-5 * x.abs().max(1e-3);
    (f(x + h) - f(x - h)) / (2.0 * h)
}

#[test]
fn given_points_when_u_runs_then_value_bits_equal_plain_and_exact_gives_zero() {
    for n in [0_u32, 1, 3, 20] {
        for mu in [0.0_f64, 0.5, 2.0, 15.0] {
            let m = Measured::new(mu, 0.1).unwrap();
            assert_eq!(
                poisson_pmf_u(n, m).unwrap().value.to_bits(),
                poisson_pmf(n, mu).unwrap().to_bits()
            );
            assert_eq!(
                poisson_cdf_u(n, m).unwrap().value.to_bits(),
                poisson_cdf(n, mu).unwrap().to_bits()
            );
            assert_eq!(
                poisson_sf_u(n, m).unwrap().value.to_bits(),
                poisson_sf(n, mu).unwrap().to_bits()
            );
            assert_eq!(poisson_pmf_u(n, Measured::exact(mu)).unwrap().std_dev, 0.0);
        }
        let c = Measured::new(0.9_f64, 0.01).unwrap();
        assert_eq!(
            upper_limit_u(n, c).unwrap().value.to_bits(),
            upper_limit(n, 0.9_f64).unwrap().to_bits()
        );
        assert_eq!(
            lower_limit_u(n, c).unwrap().value.to_bits(),
            lower_limit(n, 0.9_f64).unwrap().to_bits()
        );
        assert_eq!(upper_limit_u(n, Measured::exact(0.9)).unwrap().std_dev, 0.0);
        let [lo, up] = central_interval_u(n, c).unwrap();
        let plain = central_interval(n, 0.9_f64).unwrap();
        assert_eq!(lo.unwrap().value.to_bits(), plain[0].to_bits());
        assert_eq!(up.unwrap().value.to_bits(), plain[1].to_bits());
    }
}

#[test]
fn given_numeric_slopes_when_propagate_runs_then_gradient_agrees() {
    for n in [0_u32, 1, 4, 12] {
        for mu in [0.3_f64, 2.0, 9.0] {
            let g = poisson_pmf_propagate(n, [mu], [0.1], None)
                .unwrap()
                .gradient[0];
            let d = slope(|x| poisson_pmf(n, x).unwrap(), mu);
            assert!((g - d).abs() <= 1e-7 * d.abs().max(1e-3), "pmf {n} {mu}");
            let g = poisson_cdf_propagate(n, [mu], [0.1], None)
                .unwrap()
                .gradient[0];
            let d = slope(|x| poisson_cdf(n, x).unwrap(), mu);
            assert!((g - d).abs() <= 1e-7 * d.abs().max(1e-3), "cdf {n} {mu}");
            let g = poisson_sf_propagate(n, [mu], [0.1], None).unwrap().gradient[0];
            let d = slope(|x| poisson_sf(n, x).unwrap(), mu);
            assert!((g - d).abs() <= 1e-7 * d.abs().max(1e-3), "sf {n} {mu}");
        }
        for cl in [0.68_f64, 0.9, 0.99] {
            let g = upper_limit_propagate(n, [cl], [0.01], None)
                .unwrap()
                .gradient[0];
            let d = slope(|x| upper_limit(n, x).unwrap(), cl);
            assert!((g - d).abs() <= 1e-6 * d.abs(), "upper {n} {cl}");
            let g = lower_limit_propagate(n, [cl], [0.01], None)
                .unwrap()
                .gradient[0];
            let d = slope(|x| lower_limit(n, x).unwrap(), cl);
            assert!((g - d).abs() <= 1e-6 * d.abs().max(1e-9), "lower {n} {cl}");
            let [lo, up] = central_interval_propagate(n, [cl], [0.01], None).unwrap();
            let d = slope(|x| central_interval(n, x).unwrap()[1], cl);
            assert!(
                (up.unwrap().gradient[0] - d).abs() <= 1e-6 * d.abs(),
                "central up {n} {cl}"
            );
            let d = slope(|x| central_interval(n, x).unwrap()[0], cl);
            assert!(
                (lo.unwrap().gradient[0] - d).abs() <= 1e-6 * d.abs().max(1e-9),
                "central lo {n} {cl}"
            );
        }
    }
}

#[test]
fn given_input_near_its_range_when_u_runs_then_near_limit_names_the_input() {
    let r = poisson_pmf_u(2, Measured::new(0.1_f64, 0.1).unwrap()).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "mu"));
    assert!(
        poisson_pmf_u(2, Measured::new(5.0_f64, 0.1).unwrap())
            .unwrap()
            .warning
            .is_none()
    );
    let r = upper_limit_u(2, Measured::new(0.99_f64, 0.01).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "cl");
    assert!(
        upper_limit_u(2, Measured::new(0.9_f64, 0.01).unwrap())
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn given_bad_inputs_when_u_runs_then_errors_name_the_problem() {
    assert!(matches!(
        poisson_cdf_propagate(1, [1.0_f64], [f64::NAN], None),
        Err(UncertainError::BadStdDev { input: "mu" })
    ));
    assert!(matches!(
        poisson_cdf_u(1, Measured::exact(-1.0_f64)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        upper_limit_u(1, Measured::exact(1.5_f64)),
        Err(UncertainError::Plain(_))
    ));
    let r = [[1.0_f64]];
    assert!(poisson_sf_propagate(1, [1.0_f64], [0.1], Some(&r)).is_ok());
}

#[test]
fn given_fixed_seed_samples_when_u_runs_then_std_dev_matches_monte_carlo() {
    // A fixed-seed linear congruential generator and Box-Muller: no outside crate.
    let mut state = 0x1234_5678_9abc_def0_u64;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(state >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    };
    let (mu0, s) = (6.0_f64, 0.3_f64);
    let n: u32 = 20_000;
    let nf = f64::from(n);
    let mut vals = Vec::new();
    for _ in 0..n {
        let z = (-2.0 * next().ln()).sqrt() * (core::f64::consts::TAU * next()).cos();
        vals.push(poisson_cdf(4, mu0 + s * z).unwrap());
    }
    let mean = vals.iter().sum::<f64>() / nf;
    let sd = (vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / nf).sqrt();
    let r = poisson_cdf_u(4, Measured::new(mu0, s).unwrap()).unwrap();
    assert!((r.std_dev - sd).abs() <= 0.03 * sd, "{} {}", r.std_dev, sd);
}
