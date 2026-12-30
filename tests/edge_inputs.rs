//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_phys_stats::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Whole numbers: zero, one, the library limit and its neighbour, and the largest value (`u32` has no -1).
const WHOLE: [u32; 7] = [0, 1, 2, MAX_COUNT, MAX_COUNT + 1, MAX_MEAN + 1, u32::MAX];

// not here: batch_kernel: it has no input and gives the name of the active kernel
// not here: force_scalar_kernel: it takes a flag and gives no result
// not here: error_kind: a function of the C library only, it has no plain Rust form
// not here: error_kind_name: a function of the C library only, it has no plain Rust form
// not here: version: a function of the C library only, it gives a text

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(
    name: &str,
    a: &str,
    has_nan: bool,
    call: impl FnOnce() -> Result<R, E>,
) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a}"));
    if let Ok(value) = result {
        assert!(!has_nan, "{name}{a}: NaN was accepted");
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
/// The numbers come first, then the whole numbers.
fn sweep<const N: usize, const M: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    good_whole: [u32; M],
    call: impl Fn([f64; N], [u32; M]) -> Result<R, E>,
) {
    assert!(
        call(good, good_whole).is_ok(),
        "{name}: the good input fails"
    );
    let values = |i: usize| -> (Vec<f64>, Vec<u32>) {
        if i < N {
            (SPECIAL.to_vec(), vec![])
        } else {
            (vec![], WHOLE.to_vec())
        }
    };
    for i in 0..N + M {
        for j in i..N + M {
            let (xs, ws) = values(i);
            let (ys, vs) = values(j);
            let first = if xs.is_empty() { ws.len() } else { xs.len() };
            let second = if ys.is_empty() { vs.len() } else { ys.len() };
            for p in 0..first {
                for q in 0..second {
                    let mut a = good;
                    let mut k = good_whole;
                    if j < N {
                        a[j] = ys[q];
                    } else {
                        k[j - N] = vs[q];
                    }
                    if i < N {
                        a[i] = xs[p];
                    } else {
                        k[i - N] = ws[p];
                    }
                    let has_nan = a.iter().any(|x| x.is_nan());
                    run(name, &format!("{a:?}{k:?}"), has_nan, || call(a, k));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:literal ([$($a:ident = $good:expr),*], [$($k:ident = $kgood:expr),*]) => $call:expr;)+) => {
        $(sweep($name, [$($good),*], [$($kgood),*], |[$($a),*], [$($k),*]| $call);)+
    };
}

#[test]
fn counting_and_limits() {
    sweeps! {
        "poisson_pmf"([mu = 2.5], [n = 3]) => poisson_pmf(n, mu);
        "poisson_cdf"([mu = 2.5], [n = 3]) => poisson_cdf(n, mu);
        "poisson_sf"([mu = 2.5], [n = 3]) => poisson_sf(n, mu);
        "upper_limit"([cl = 0.9], [n = 3]) => upper_limit(n, cl);
        "lower_limit"([cl = 0.9], [n = 3]) => lower_limit(n, cl);
        "central_interval"([cl = 0.9], [n = 3]) => central_interval(n, cl);
        "discovery_p_value"([b = 2.0], [n = 5]) => discovery_p_value(n, b);
        "lr_discovery_z"([b = 2.0], [n = 5]) => lr_discovery_z(n, b);
        "discovery_count"([b = 2.0, z = 3.0], []) => discovery_count(b, z);
        "cls_values"([s = 1.0, b = 2.0], [n = 3]) => cls_values(n, s, b);
        "cls_upper_limit"([b = 2.0, cl = 0.95], [n = 3]) => cls_upper_limit(n, b, cl);
        "cls_expected_limits"([b = 2.0, cl = 0.95], []) => cls_expected_limits(b, cl);
        "fc_acceptance"([mu = 1.0, b = 2.0, cl = 0.9], []) => fc_acceptance(mu, b, cl);
        "fc_interval"([b = 1.0, cl = 0.9, step = 0.5, mu_max = 20.0], [n = 3]) => {
            fc_interval(n, b, cl, step, mu_max)
        };
    }
}

#[test]
fn significance_and_normal() {
    sweeps! {
        "normal_sf"([z = 1.0], []) => normal_sf(z);
        "normal_cdf"([z = 1.0], []) => normal_cdf(z);
        "z_from_p"([p = 0.1], []) => z_from_p(p);
        "asimov_discovery_z"([s = 1.0, b = 2.0], []) => asimov_discovery_z(s, b);
        "asimov_discovery_z_unc"([s = 1.0, b = 2.0, sigma = 0.5], []) => asimov_discovery_z_unc(s, b, sigma);
        "asimov_exclusion_z"([s = 1.0, b = 2.0], []) => asimov_exclusion_z(s, b);
        "p_value_from_q"([q = 2.0], []) => p_value_from_q(q);
        "p_value_q_tilde"([q = 2.0, r = 1.0], []) => p_value_q_tilde(q, r);
        "cls_from_q"([q = 1.0, qa = 4.0], []) => cls_from_q(q, qa);
        "expected_cls_limit"([sigma = 1.0, cl = 0.95, n_sigma = 0.0], []) => expected_cls_limit(sigma, cl, n_sigma);
        "li_ma_z"([alpha = 0.5], [on = 5, off = 8]) => li_ma_z(on, off, alpha);
        "onoff_profile_b"([tau = 2.0, s = 1.0], [on = 5, off = 8]) => onoff_profile_b(on, off, tau, s);
        "onoff_q"([tau = 2.0, s = 1.0], [on = 5, off = 8]) => onoff_q(on, off, tau, s);
        "onoff_p_bi"([tau = 2.0], [on = 5, off = 8]) => onoff_p_bi(on, off, tau);
        "onoff_z_bi"([tau = 2.0], [on = 5, off = 8]) => onoff_z_bi(on, off, tau);
        "gross_vitells_p_global"([q = 6.0, n_ref = 0.5, q_ref = 1.0], []) => gross_vitells_p_global(q, n_ref, q_ref);
        "trials_factor"([q = 6.0, n_ref = 0.5, q_ref = 1.0], []) => trials_factor(q, n_ref, q_ref);
        "sidak_p_global"([p = 0.1, trials = 5.0], []) => sidak_p_global(p, trials);
    }
}

#[test]
fn intervals_and_fractions() {
    sweeps! {
        "fc_gauss_acceptance"([m = 1.0, cl = 0.9], []) => fc_gauss_acceptance(m, cl);
        "fc_gauss_interval"([x = 1.0, cl = 0.9], []) => fc_gauss_interval(x, cl);
        "fc_gauss_interval_sigma"([x = 1.0, sigma = 2.0, cl = 0.9], []) => fc_gauss_interval_sigma(x, sigma, cl);
        "beta_cdf"([x = 0.5, a = 2.0, b = 3.0], []) => beta_cdf(x, a, b);
        "beta_quantile"([p = 0.5, a = 2.0, b = 3.0], []) => beta_quantile(p, a, b);
        "fraction_interval_bayes"([cl = 0.9, pa = 1.0, pb = 1.0], [k = 3, n = 10]) => {
            fraction_interval_bayes(k, n, cl, pa, pb)
        };
        "fraction_interval_exact"([cl = 0.9], [k = 3, n = 10]) => fraction_interval_exact(k, n, cl);
        "fraction_interval_wilson"([cl = 0.9], [k = 3, n = 10]) => fraction_interval_wilson(k, n, cl);
        "fraction_median_bayes"([pa = 1.0, pb = 1.0], [k = 3, n = 10]) => fraction_median_bayes(k, n, pa, pb);
        "count_ratio_interval"([ea = 1.0, eb = 2.0, cl = 0.9], [a = 3, b = 10]) => {
            count_ratio_interval(a, b, ea, eb, cl, RatioMethod::Exact)
        };
        "count_ratio_interval"([ea = 1.0, eb = 2.0, cl = 0.9], [a = 3, b = 10]) => {
            count_ratio_interval(a, b, ea, eb, cl, RatioMethod::Wilson)
        };
        "count_ratio_interval"([ea = 1.0, eb = 2.0, cl = 0.9, pa = 1.0, pb = 1.0], [a = 3, b = 10]) => {
            count_ratio_interval(a, b, ea, eb, cl, RatioMethod::Bayes { prior_a: pa, prior_b: pb })
        };
        "hardness_ratio_interval"([eh = 1.0, es = 2.0, cl = 0.9], [h = 3, s = 10]) => {
            hardness_ratio_interval(h, s, eh, es, cl, RatioMethod::Exact)
        };
        "hardness_ratio_interval"([eh = 1.0, es = 2.0, cl = 0.9, pa = 1.0, pb = 1.0], [h = 3, s = 10]) => {
            hardness_ratio_interval(h, s, eh, es, cl, RatioMethod::Bayes { prior_a: pa, prior_b: pb })
        };
    }
}

#[test]
fn fit_statistics() {
    sweeps! {
        "cash"([m0 = 1.5, m1 = 2.5], [c0 = 1, c1 = 2]) => cash(&[c0, c1], &[m0, m1]);
        "cstat"([m0 = 1.5, m1 = 2.5], [c0 = 1, c1 = 2]) => cstat(&[c0, c1], &[m0, m1]);
        "cstat_expected"([m0 = 1.5, m1 = 2.5], []) => cstat_expected(&[m0, m1]);
        "wstat"([tau = 1.0, m0 = 1.5, m1 = 2.5], [on = 3, off = 4]) => {
            wstat(&[on, 2], &[off, 5], tau, &[m0, m1])
        };
    }
}

/// An empty list and a list of the wrong length give an error, never a panic.
#[test]
fn empty_lists_and_wrong_lengths() {
    let none: [f64; 0] = [];
    run("cash", "[]", false, || cash(&[], &none));
    run("cash", "[1][]", false, || cash(&[1], &none));
    run("cash", "[][1.0]", false, || cash(&[], &[1.0]));
    run("cash", "[1,2][1.0]", false, || cash(&[1, 2], &[1.0]));
    run("cstat", "[]", false, || cstat(&[], &none));
    run("cstat", "[1][1.0,2.0]", false, || cstat(&[1], &[1.0, 2.0]));
    run("cstat_expected", "[]", false, || cstat_expected(&none));
    run("wstat", "[]", false, || wstat(&[], &[], 1.0, &none));
    run("wstat", "[1][]", false, || wstat(&[1], &[], 1.0, &[1.0]));
    run("wstat", "[1][2][]", false, || wstat(&[1], &[2], 1.0, &none));
    run("wstat", "[1,2][2][1.0]", false, || {
        wstat(&[1, 2], &[2], 1.0, &[1.0])
    });
    run("wstat", "[1][2][1.0,2.0]", false, || {
        wstat(&[1], &[2], 1.0, &[1.0, 2.0])
    });
    for e in [
        cash(&[], &none).map(|_| ()),
        cstat(&[1], &[1.0, 2.0]).map(|_| ()),
    ] {
        assert!(e.is_err(), "a wrong length was accepted");
    }
}
