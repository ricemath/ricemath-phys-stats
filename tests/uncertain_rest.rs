// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Fixed-seed Monte Carlo tests of generated uncertainty forms.
use ricemath_phys_stats::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!(
            (got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}
fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn beta_cdf_u_agrees_with_monte_carlo() {
    let r = ricemath_phys_stats::uncertain_rest::beta_cdf_u(
        m(0.4, 0.001),
        m(2.0, 0.005),
        m(3.0, 0.008),
    )
    .unwrap();
    let f = |[x, a, b]: &[f64; 3]| [ricemath_phys_stats::beta::beta_cdf(*x, *a, *b).unwrap()];
    check(
        "beta_cdf",
        [0.4, 2.0, 3.0],
        [0.001, 0.005, 0.008],
        f,
        [(r.value, r.std_dev)],
    );
    let exact = ricemath_phys_stats::uncertain_rest::beta_cdf_u(
        Measured::exact(0.4_f64),
        Measured::exact(2.0_f64),
        Measured::exact(3.0_f64),
    )
    .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::beta_cdf_u(
        Measured::new(0.4_f32, 0.001_f32).unwrap(),
        Measured::new(2.0_f32, 0.005_f32).unwrap(),
        Measured::new(3.0_f32, 0.008_f32).unwrap(),
    )
    .unwrap();
    let plain_single = ricemath_phys_stats::beta::beta_cdf(0.4_f32, 2.0_f32, 3.0_f32).unwrap();

    assert_eq!(exact.std_dev.to_bits(), 0.0_f64.to_bits());
    assert_eq!(single.value.to_bits(), plain_single.to_bits());
}

#[test]
fn beta_quantile_u_agrees_with_monte_carlo() {
    let r = ricemath_phys_stats::uncertain_rest::beta_quantile_u(
        m(0.4, 0.001),
        m(2.0, 0.005),
        m(3.0, 0.008),
    )
    .unwrap();
    let f = |[p, a, b]: &[f64; 3]| [ricemath_phys_stats::beta::beta_quantile(*p, *a, *b).unwrap()];
    check(
        "beta_quantile",
        [0.4, 2.0, 3.0],
        [0.001, 0.005, 0.008],
        f,
        [(r.value, r.std_dev)],
    );
    let exact = ricemath_phys_stats::uncertain_rest::beta_quantile_u(
        Measured::exact(0.4_f64),
        Measured::exact(2.0_f64),
        Measured::exact(3.0_f64),
    )
    .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::beta_quantile_u(
        Measured::new(0.4_f32, 0.001_f32).unwrap(),
        Measured::new(2.0_f32, 0.005_f32).unwrap(),
        Measured::new(3.0_f32, 0.008_f32).unwrap(),
    )
    .unwrap();
    let plain_single = ricemath_phys_stats::beta::beta_quantile(0.4_f32, 2.0_f32, 3.0_f32).unwrap();

    assert_eq!(exact.std_dev.to_bits(), 0.0_f64.to_bits());
    assert_eq!(single.value.to_bits(), plain_single.to_bits());
}

#[test]
fn fc_gauss_acceptance_u_agrees_with_monte_carlo() {
    let r =
        ricemath_phys_stats::uncertain_rest::fc_gauss_acceptance_u(m(3.0, 0.008), m(0.9, 0.001))
            .unwrap();
    let f =
        |[m, cl]: &[f64; 2]| ricemath_phys_stats::fc_gauss::fc_gauss_acceptance(*m, *cl).unwrap();
    check(
        "fc_gauss_acceptance",
        [3.0, 0.9],
        [0.008, 0.001],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
    let exact = ricemath_phys_stats::uncertain_rest::fc_gauss_acceptance_u(
        Measured::exact(3.0_f64),
        Measured::exact(0.9_f64),
    )
    .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::fc_gauss_acceptance_u(
        Measured::new(3.0_f32, 0.008_f32).unwrap(),
        Measured::new(0.9_f32, 0.001_f32).unwrap(),
    )
    .unwrap();
    let plain_single =
        ricemath_phys_stats::fc_gauss::fc_gauss_acceptance(3.0_f32, 0.9_f32).unwrap();

    for r in exact {
        assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    }
    for (r, p) in single.into_iter().zip(plain_single) {
        assert_eq!(r.value.to_bits(), p.to_bits());
    }
}

#[test]
fn fc_gauss_interval_u_agrees_with_monte_carlo() {
    let r = ricemath_phys_stats::uncertain_rest::fc_gauss_interval_u(m(3.0, 0.008), m(0.9, 0.001))
        .unwrap();
    let f = |[x, cl]: &[f64; 2]| ricemath_phys_stats::fc_gauss::fc_gauss_interval(*x, *cl).unwrap();
    check(
        "fc_gauss_interval",
        [3.0, 0.9],
        [0.008, 0.001],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
    let exact = ricemath_phys_stats::uncertain_rest::fc_gauss_interval_u(
        Measured::exact(3.0_f64),
        Measured::exact(0.9_f64),
    )
    .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::fc_gauss_interval_u(
        Measured::new(3.0_f32, 0.008_f32).unwrap(),
        Measured::new(0.9_f32, 0.001_f32).unwrap(),
    )
    .unwrap();
    let plain_single = ricemath_phys_stats::fc_gauss::fc_gauss_interval(3.0_f32, 0.9_f32).unwrap();

    for r in exact {
        assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    }
    for (r, p) in single.into_iter().zip(plain_single) {
        assert_eq!(r.value.to_bits(), p.to_bits());
    }
}

#[test]
fn fc_gauss_interval_sigma_u_agrees_with_monte_carlo() {
    let r = ricemath_phys_stats::uncertain_rest::fc_gauss_interval_sigma_u(
        m(6.0, 0.015),
        m(2.0, 0.005),
        m(0.9, 0.001),
    )
    .unwrap();
    let f = |[x, sigma, cl]: &[f64; 3]| {
        ricemath_phys_stats::fc_gauss::fc_gauss_interval_sigma(*x, *sigma, *cl).unwrap()
    };
    check(
        "fc_gauss_interval_sigma",
        [6.0, 2.0, 0.9],
        [0.015, 0.005, 0.001],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
    let exact = ricemath_phys_stats::uncertain_rest::fc_gauss_interval_sigma_u(
        Measured::exact(6.0_f64),
        Measured::exact(2.0_f64),
        Measured::exact(0.9_f64),
    )
    .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::fc_gauss_interval_sigma_u(
        Measured::new(6.0_f32, 0.015_f32).unwrap(),
        Measured::new(2.0_f32, 0.005_f32).unwrap(),
        Measured::new(0.9_f32, 0.001_f32).unwrap(),
    )
    .unwrap();
    let plain_single =
        ricemath_phys_stats::fc_gauss::fc_gauss_interval_sigma(6.0_f32, 2.0_f32, 0.9_f32).unwrap();

    for r in exact {
        assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    }
    for (r, p) in single.into_iter().zip(plain_single) {
        assert_eq!(r.value.to_bits(), p.to_bits());
    }
}

#[test]
fn fraction_interval_bayes_u_agrees_with_monte_carlo() {
    let r = ricemath_phys_stats::uncertain_rest::fraction_interval_bayes_u(
        5,
        12,
        m(0.9, 0.001),
        m(1.2, 0.003),
        m(1.4, 0.004),
    )
    .unwrap();
    let f = |[cl, prior_a, prior_b]: &[f64; 3]| {
        ricemath_phys_stats::fraction::fraction_interval_bayes(5, 12, *cl, *prior_a, *prior_b)
            .unwrap()
    };
    check(
        "fraction_interval_bayes",
        [0.9, 1.2, 1.4],
        [0.001, 0.003, 0.004],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
    let exact = ricemath_phys_stats::uncertain_rest::fraction_interval_bayes_u(
        5,
        12,
        Measured::exact(0.9_f64),
        Measured::exact(1.2_f64),
        Measured::exact(1.4_f64),
    )
    .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::fraction_interval_bayes_u(
        5,
        12,
        Measured::new(0.9_f32, 0.001_f32).unwrap(),
        Measured::new(1.2_f32, 0.003_f32).unwrap(),
        Measured::new(1.4_f32, 0.004_f32).unwrap(),
    )
    .unwrap();
    let plain_single =
        ricemath_phys_stats::fraction::fraction_interval_bayes(5, 12, 0.9_f32, 1.2_f32, 1.4_f32)
            .unwrap();

    for r in exact {
        assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    }
    for (r, p) in single.into_iter().zip(plain_single) {
        assert_eq!(r.value.to_bits(), p.to_bits());
    }
}

#[test]
fn fraction_median_bayes_u_agrees_with_monte_carlo() {
    let r = ricemath_phys_stats::uncertain_rest::fraction_median_bayes_u(
        5,
        12,
        m(1.2, 0.003),
        m(1.4, 0.004),
    )
    .unwrap();
    let f = |[prior_a, prior_b]: &[f64; 2]| {
        [
            ricemath_phys_stats::fraction::fraction_median_bayes(5, 12, *prior_a, *prior_b)
                .unwrap(),
        ]
    };
    check(
        "fraction_median_bayes",
        [1.2, 1.4],
        [0.003, 0.004],
        f,
        [(r.value, r.std_dev)],
    );
    let exact = ricemath_phys_stats::uncertain_rest::fraction_median_bayes_u(
        5,
        12,
        Measured::exact(1.2_f64),
        Measured::exact(1.4_f64),
    )
    .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::fraction_median_bayes_u(
        5,
        12,
        Measured::new(1.2_f32, 0.003_f32).unwrap(),
        Measured::new(1.4_f32, 0.004_f32).unwrap(),
    )
    .unwrap();
    let plain_single =
        ricemath_phys_stats::fraction::fraction_median_bayes(5, 12, 1.2_f32, 1.4_f32).unwrap();

    assert_eq!(exact.std_dev.to_bits(), 0.0_f64.to_bits());
    assert_eq!(single.value.to_bits(), plain_single.to_bits());
}

#[test]
fn fraction_interval_exact_u_agrees_with_monte_carlo() {
    let r = ricemath_phys_stats::uncertain_rest::fraction_interval_exact_u(5, 12, m(0.9, 0.001))
        .unwrap();
    let f = |[cl]: &[f64; 1]| {
        ricemath_phys_stats::fraction::fraction_interval_exact(5, 12, *cl).unwrap()
    };
    check(
        "fraction_interval_exact",
        [0.9],
        [0.001],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
    let exact = ricemath_phys_stats::uncertain_rest::fraction_interval_exact_u(
        5,
        12,
        Measured::exact(0.9_f64),
    )
    .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::fraction_interval_exact_u(
        5,
        12,
        Measured::new(0.9_f32, 0.001_f32).unwrap(),
    )
    .unwrap();
    let plain_single =
        ricemath_phys_stats::fraction::fraction_interval_exact(5, 12, 0.9_f32).unwrap();

    for r in exact {
        assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    }
    for (r, p) in single.into_iter().zip(plain_single) {
        assert_eq!(r.value.to_bits(), p.to_bits());
    }
}

#[test]
fn fraction_interval_wilson_u_agrees_with_monte_carlo() {
    let r = ricemath_phys_stats::uncertain_rest::fraction_interval_wilson_u(5, 12, m(0.9, 0.001))
        .unwrap();
    let f = |[cl]: &[f64; 1]| {
        ricemath_phys_stats::fraction::fraction_interval_wilson(5, 12, *cl).unwrap()
    };
    check(
        "fraction_interval_wilson",
        [0.9],
        [0.001],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
    let exact = ricemath_phys_stats::uncertain_rest::fraction_interval_wilson_u(
        5,
        12,
        Measured::exact(0.9_f64),
    )
    .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::fraction_interval_wilson_u(
        5,
        12,
        Measured::new(0.9_f32, 0.001_f32).unwrap(),
    )
    .unwrap();
    let plain_single =
        ricemath_phys_stats::fraction::fraction_interval_wilson(5, 12, 0.9_f32).unwrap();

    for r in exact {
        assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    }
    for (r, p) in single.into_iter().zip(plain_single) {
        assert_eq!(r.value.to_bits(), p.to_bits());
    }
}

#[test]
fn onoff_p_bi_u_agrees_with_monte_carlo() {
    let r = ricemath_phys_stats::uncertain_rest::onoff_p_bi_u(15, 20, m(2.0, 0.005)).unwrap();
    let f = |[tau]: &[f64; 1]| [ricemath_phys_stats::onoff::onoff_p_bi(15, 20, *tau).unwrap()];
    check("onoff_p_bi", [2.0], [0.005], f, [(r.value, r.std_dev)]);
    let exact = ricemath_phys_stats::uncertain_rest::onoff_p_bi_u(15, 20, Measured::exact(2.0_f64))
        .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::onoff_p_bi_u(
        15,
        20,
        Measured::new(2.0_f32, 0.005_f32).unwrap(),
    )
    .unwrap();
    let plain_single = ricemath_phys_stats::onoff::onoff_p_bi(15, 20, 2.0_f32).unwrap();

    assert_eq!(exact.std_dev.to_bits(), 0.0_f64.to_bits());
    assert_eq!(single.value.to_bits(), plain_single.to_bits());
}

#[test]
fn onoff_z_bi_u_agrees_with_monte_carlo() {
    let r = ricemath_phys_stats::uncertain_rest::onoff_z_bi_u(15, 20, m(2.0, 0.005)).unwrap();
    let f = |[tau]: &[f64; 1]| [ricemath_phys_stats::onoff::onoff_z_bi(15, 20, *tau).unwrap()];
    check("onoff_z_bi", [2.0], [0.005], f, [(r.value, r.std_dev)]);
    let exact = ricemath_phys_stats::uncertain_rest::onoff_z_bi_u(15, 20, Measured::exact(2.0_f64))
        .unwrap();
    let single = ricemath_phys_stats::uncertain_rest::onoff_z_bi_u(
        15,
        20,
        Measured::new(2.0_f32, 0.005_f32).unwrap(),
    )
    .unwrap();
    let plain_single = ricemath_phys_stats::onoff::onoff_z_bi(15, 20, 2.0_f32).unwrap();

    assert_eq!(exact.std_dev.to_bits(), 0.0_f64.to_bits());
    assert_eq!(single.value.to_bits(), plain_single.to_bits());
}
use ricemath_phys_stats::{RatioMethod, cash, count_ratio};
#[test]
fn ratios_match_analytic_derivatives_and_plain_bits() {
    let (lo, hi) = count_ratio::count_ratio_interval_u(
        5,
        12,
        m(2.0, 0.006),
        m(3.0, 0.012),
        0.9,
        RatioMethod::Exact,
    )
    .unwrap();
    let (a, b) =
        count_ratio::count_ratio_interval(5, 12, 2.0_f64, 3.0, 0.9, RatioMethod::Exact).unwrap();
    let relative = libm::hypot(0.003, 0.004);
    for (r, v) in [(lo, a), (hi.unwrap(), b.unwrap())] {
        assert_eq!(r.value.to_bits(), v.to_bits());
        assert!((r.std_dev - v * relative).abs() <= 1e-6 * r.std_dev);
    }
    let h = count_ratio::hardness_ratio_interval_u(
        5,
        12,
        m(2.0, 0.006),
        m(3.0, 0.012),
        0.9,
        RatioMethod::Exact,
    )
    .unwrap();
    let plain =
        count_ratio::hardness_ratio_interval(5, 12, 2.0_f64, 3.0, 0.9, RatioMethod::Exact).unwrap();
    for ((r, v), ratio) in h.into_iter().zip(plain).zip([a, b.unwrap()]) {
        assert_eq!(r.value.to_bits(), v.to_bits());
        let expected = 2.0 * ratio / (1.0 + ratio).powi(2) * relative;
        assert!((r.std_dev - expected).abs() <= 1e-6 * expected);
    }
}
#[test]
fn absent_ratio_limit_stays_absent_and_hardness_endpoint_is_exact() {
    let (_, hi) = count_ratio::count_ratio_interval_u(
        5,
        0,
        m(2.0, 0.006),
        m(3.0, 0.012),
        0.9,
        RatioMethod::Exact,
    )
    .unwrap();
    assert!(hi.is_none());
    let h = count_ratio::hardness_ratio_interval_u(
        5,
        0,
        m(2.0, 0.006),
        m(3.0, 0.012),
        0.9,
        RatioMethod::Exact,
    )
    .unwrap();
    assert_eq!(h[1].value.to_bits(), 1.0_f64.to_bits());
    assert_eq!(h[1].std_dev.to_bits(), 0.0_f64.to_bits());
}
#[test]
fn wstat_matches_envelope_derivatives_and_plain_bits() {
    let mut work = [0.0; 2];
    let signals = [m(3.0, 0.009), m(1.0, 0.003)];
    let r = cash::wstat_u(&[10, 3], &[20, 4], m(2.0, 0.006), &signals, &mut work).unwrap();
    assert_eq!(
        r.value.to_bits(),
        cash::wstat(&[10, 3], &[20, 4], 2.0_f64, &[3.0, 1.0])
            .unwrap()
            .to_bits()
    );
    let mut variance = 0.0;
    let mut gt = 0.0;
    for (on, off, s, sd) in [(10, 20, 3.0, 0.009), (3, 4, 1.0, 0.003)] {
        let b = ricemath_phys_stats::onoff_profile_b(on, off, 2.0, s).unwrap();
        let gs = 2.0 * (1.0 - f64::from(on) / (s + b));
        gt += 2.0 * (b - f64::from(off) / 2.0);
        variance += (gs * sd).powi(2);
    }
    let expected = libm::sqrt(variance + (gt * 0.006).powi(2));
    assert!((r.std_dev - expected).abs() <= 1e-6 * expected);
    assert!(cash::wstat_u(&[1], &[2], m(2.0, 0.0), &[m(1.0, 0.0)], &mut []).is_err());
}

#[test]
fn given_boundary_inputs_then_warning_or_unavailable_is_reported() {
    use ricemath_phys_stats::uncertain::{UncertainError, WarningKind};
    use ricemath_phys_stats::uncertain_rest::{beta_cdf_u, beta_quantile_u};
    let exact = Measured::<f64>::exact;
    let r = beta_cdf_u(m(0.001, 0.002), exact(1.0), exact(1.0)).unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(r.warning.unwrap().input, "x");
    assert!(matches!(
        beta_cdf_u(m(0.0, 0.001), exact(0.5), exact(1.0)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        beta_quantile_u(m(-0.1, 0.001), exact(1.0), exact(1.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(beta_cdf_u(exact(0.0), exact(0.5), exact(1.0)).is_ok());
}
#[test]
fn given_measured_exposures_then_all_methods_preserve_f32_values() {
    let m = |v| Measured::new(v, 0.001_f32).unwrap();
    for method in [
        RatioMethod::Exact,
        RatioMethod::Wilson,
        RatioMethod::Bayes {
            prior_a: 1.0,
            prior_b: 1.0,
        },
    ] {
        let (a, b) =
            count_ratio::count_ratio_interval_u(5, 12, m(2.0), m(3.0), 0.9, method).unwrap();
        let (x, y) = count_ratio::count_ratio_interval(5, 12, 2.0_f32, 3.0, 0.9, method).unwrap();
        assert_eq!(a.value.to_bits(), x.to_bits());
        assert_eq!(b.unwrap().value.to_bits(), y.unwrap().to_bits());
        let h = count_ratio::hardness_ratio_interval_u(5, 12, m(2.0), m(3.0), 0.9, method).unwrap();
        let p = count_ratio::hardness_ratio_interval(5, 12, 2.0_f32, 3.0, 0.9, method).unwrap();
        for (r, v) in h.into_iter().zip(p) {
            assert_eq!(r.value.to_bits(), v.to_bits());
        }
    }
    let r = cash::wstat_u(&[10], &[20], m(2.0), &[m(3.0)], &mut [0.0]).unwrap();
    let p = cash::wstat(&[10], &[20], 2.0_f32, &[3.0]).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
}
