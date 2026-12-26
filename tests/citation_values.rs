//! Numeric checks of the formulas that the bibliography register cites (docs/bibliography/functions.toml).
//! Each test calculates its expected value from the printed formula of the cited place, or from the
//! starting equation of a derivation, with `libm` only. No value is typed from a table.

use ricemath_phys_stats::asimov::asimov_discovery_z_unc;
use ricemath_phys_stats::asymptotic::{
    cls_from_q, expected_cls_limit, p_value_from_q, p_value_q_tilde,
};
use ricemath_phys_stats::cash::cstat_expected;
use ricemath_phys_stats::fc_gauss::{fc_gauss_acceptance, fc_gauss_interval};
use ricemath_phys_stats::fc_poisson::{fc_acceptance, fc_interval};
use ricemath_phys_stats::lee::gross_vitells_p_global;
use ricemath_phys_stats::onoff::{li_ma_z, onoff_p_bi, onoff_z_bi};

/// Upper tail of the standard normal law.
fn q_tail(z: f64) -> f64 {
    0.5 * libm::erfc(z / core::f64::consts::SQRT_2)
}

/// Distribution function of the standard normal law.
fn phi(z: f64) -> f64 {
    0.5 * libm::erfc(-z / core::f64::consts::SQRT_2)
}

fn close(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs().max(1e-300), "{a} vs {b}");
}

/// Poisson probability.
fn pmf(n: u32, m: f64) -> f64 {
    if m == 0.0 {
        return if n == 0 { 1.0 } else { 0.0 };
    }
    libm::exp(f64::from(n) * libm::log(m) - m - libm::lgamma(f64::from(n) + 1.0))
}

#[test]
fn cowan2011_p_value_from_q_eqs_52_53_59_60() {
    let q = 4.0;
    let [p, z] = p_value_from_q(q).unwrap();
    close(z, libm::sqrt(q), 1e-14);
    close(p, 1.0 - phi(libm::sqrt(q)), 1e-12);
}

#[test]
fn cowan2011_p_value_q_tilde_eqs_66_67_68() {
    let (q_high, ratio) = (9.0, 2.0);
    let [p, z] = p_value_q_tilde(q_high, ratio).unwrap();
    close(z, (q_high + ratio * ratio) / (2.0 * ratio), 1e-14);
    close(p, 1.0 - phi(z), 1e-12);
    let [p, z] = p_value_q_tilde(1.0, ratio).unwrap();
    close(z, 1.0, 1e-14);
    close(p, 1.0 - phi(1.0), 1e-12);
}

#[test]
fn cls_from_q_follows_the_derived_wald_form() {
    let (q, q_a) = (2.5, 6.25);
    let expected = q_tail(libm::sqrt(q)) / phi(libm::sqrt(q_a) - libm::sqrt(q));
    close(cls_from_q(q, q_a).unwrap(), expected, 1e-12);
}

#[test]
fn expected_cls_limit_solves_the_derived_equation() {
    // Derivation: the limit satisfies Q(mu/sigma - N) = alpha Phi(N).
    let (sigma, cl, n) = (1.5, 0.95, 1.0);
    let mu = expected_cls_limit(sigma, cl, n).unwrap();
    close(q_tail(mu / sigma - n), (1.0 - cl) * phi(n), 1e-9);
}

/// ln L(s, b) of n ~ Pois(s + b) and m ~ Pois(t b), without the factorial terms.
fn ln_l(n: f64, m: f64, t: f64, s: f64, b: f64) -> f64 {
    n * libm::log(s + b) - (s + b) + m * libm::log(t * b) - t * b
}

#[test]
fn asimov_discovery_z_unc_starting_equation() {
    let (s, b, sigma_b) = (7.0, 12.0, 3.0);
    let t = b / (sigma_b * sigma_b);
    let (n, m) = (s + b, t * b);
    // The profile b1 for s = 0 is a stationary point of ln L(0, b).
    let b1 = (n + m) / (1.0 + t);
    let h = 1e-5;
    let slope = (ln_l(n, m, t, 0.0, b1 + h) - ln_l(n, m, t, 0.0, b1 - h)) / (2.0 * h);
    assert!(slope.abs() < 1e-7, "slope {slope}");
    let q0 = -2.0 * (ln_l(n, m, t, 0.0, b1) - ln_l(n, m, t, s, b));
    close(
        asimov_discovery_z_unc(s, b, sigma_b).unwrap(),
        libm::sqrt(q0),
        1e-11,
    );
}

/// Poisson ordering of Feldman and Cousins (1998), Eq. (4.1).
fn fc_accept_reference(mu: f64, b: f64, cl: f64) -> [u32; 2] {
    let mut counts: Vec<(f64, u32)> = (0..200u32)
        .map(|n| {
            let best = (f64::from(n) - b).max(0.0);
            (pmf(n, mu + b) / pmf(n, best + b), n)
        })
        .collect();
    counts.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
    let (mut sum, mut lo, mut hi) = (0.0, u32::MAX, 0);
    for (_, n) in counts {
        sum += pmf(n, mu + b);
        lo = lo.min(n);
        hi = hi.max(n);
        if sum >= cl {
            break;
        }
    }
    [lo, hi]
}

#[test]
fn feldman1998_fc_acceptance_eq_4_1() {
    for mu in [0.5, 2.0, 4.5] {
        assert_eq!(
            fc_acceptance(mu, 3.0, 0.9).unwrap(),
            fc_accept_reference(mu, 3.0, 0.9)
        );
    }
}

#[test]
fn feldman1998_fc_interval_is_the_set_of_accepting_mu() {
    let (n, b, cl, step, mu_max) = (4u32, 3.0, 0.9, 0.01, 20.0);
    let [lo, hi] = fc_interval(n, b, cl, step, mu_max).unwrap();
    let accepts = |k: u32| {
        let [a, z] = fc_accept_reference(f64::from(k) * step, b, cl);
        a <= n && n <= z
    };
    let ks: Vec<u32> = (0..=2000).filter(|&k| accepts(k)).collect();
    close(lo, f64::from(ks[0]) * step, 1e-12);
    close(hi, f64::from(*ks.last().unwrap()) * step, 1e-12);
}

#[test]
fn feldman1998_fc_gauss_acceptance_eqs_4_2_4_3() {
    let (m, cl) = (1.0, 0.9);
    let [x1, x2] = fc_gauss_acceptance(m, cl).unwrap();
    let ln_r = |x: f64| {
        if x >= 0.0 {
            -(x - m) * (x - m) / 2.0
        } else {
            x * m - m * m / 2.0
        }
    };
    assert!(x1 < 0.0);
    assert!((ln_r(x1) - ln_r(x2)).abs() < 1e-9);
    close(phi(x2 - m) - phi(x1 - m), cl, 1e-9);
    close((x2 - m) * (x2 - m), m * m - 2.0 * x1 * m, 1e-9);
}

#[test]
fn feldman1998_fc_gauss_interval_ends_touch_the_acceptance_band() {
    let (x, cl) = (-0.5, 0.9);
    let [lo, hi] = fc_gauss_interval(x, cl).unwrap();
    close(lo, 0.0, 1e-12);
    close(fc_gauss_acceptance(hi, cl).unwrap()[0], x, 1e-7);
}

#[test]
fn gross2010_gross_vitells_p_global_eq_5() {
    let (q, n_ref, q_ref) = (9.0, 3.0, 4.0);
    let expected = q_tail(libm::sqrt(q)) + n_ref * libm::exp(-(q - q_ref) / 2.0);
    close(
        gross_vitells_p_global(q, n_ref, q_ref).unwrap(),
        expected,
        1e-12,
    );
}

#[test]
fn cousins2008_onoff_p_bi_eqs_13_14() {
    let (n_on, n_off, tau) = (5u32, 7u32, 2.0);
    let n_tot = n_on + n_off;
    let rho = 1.0 / (1.0 + tau);
    let mut p = 0.0;
    for j in n_on..=n_tot {
        let ln_c = libm::lgamma(f64::from(n_tot) + 1.0)
            - libm::lgamma(f64::from(j) + 1.0)
            - libm::lgamma(f64::from(n_tot - j) + 1.0);
        p += libm::exp(
            ln_c + f64::from(j) * libm::log(rho) + f64::from(n_tot - j) * libm::log(1.0 - rho),
        );
    }
    close(onoff_p_bi(n_on, n_off, tau).unwrap(), p, 1e-10);
    close(q_tail(onoff_z_bi(n_on, n_off, tau).unwrap()), p, 1e-9);
}

#[test]
fn li_ma_z_follows_the_derived_likelihood_ratio() {
    let (n_on, n_off, alpha) = (20.0f64, 30.0f64, 0.5);
    let b = (n_on + n_off) / (1.0 + alpha);
    let z2 = 2.0 * (n_on * libm::log(n_on / (alpha * b)) + n_off * libm::log(n_off / b));
    close(li_ma_z(20, 30, alpha).unwrap(), libm::sqrt(z2), 1e-12);
    // The sign is the sign of n_on - alpha n_off: here 10 - 20 < 0.
    assert!(li_ma_z(10, 40, alpha).unwrap() < 0.0);
    assert!(li_ma_z(20, 30, alpha).unwrap() > 0.0);
}

#[test]
fn cstat_expected_matches_the_defining_sums() {
    let m = 3.0;
    let term = |n: u32| {
        let k = f64::from(n);
        if n == 0 {
            2.0 * m
        } else {
            2.0 * (m - k + k * libm::log(k / m))
        }
    };
    let mean: f64 = (0..200).map(|n| pmf(n, m) * term(n)).sum();
    let var: f64 = (0..200).map(|n| pmf(n, m) * (term(n) - mean).powi(2)).sum();
    let [e, v] = cstat_expected(&[m]).unwrap();
    close(e, mean, 1e-9);
    close(v, var, 1e-9);
}
