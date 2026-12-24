//! Tests of `beta_cdf`, `beta_quantile`, the fraction intervals and the Cash statistics.
//!
//! Route O: the rows of `tests/data/fraction_cash.tsv` (mpmath at 60 digits, made by
//! `tools/oracle/gen_fraction_cash.py`). Route P: identities and properties below. The printed
//! row `n = 10` of Cameron (2011, Table 1, `read: direct`) is a cited source value, not a fixture.

use ricemath_phys_stats::{
    Error, beta_cdf, beta_quantile, cash, cstat, cstat_expected, fraction_interval_bayes,
    fraction_interval_exact, fraction_interval_wilson, fraction_median_bayes, li_ma_z,
    lr_discovery_z, onoff_q, wstat, z_from_p,
};

struct Row {
    kind: String,
    args: Vec<String>,
    vals: Vec<f64>,
}

fn rows() -> Vec<Row> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/fraction_cash.tsv"
    ))
    .unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| {
            let mut parts = l.split('\t');
            let kind = parts.next().unwrap().to_string();
            let args = parts
                .next()
                .unwrap()
                .split('|')
                .map(str::to_string)
                .collect();
            let vals = parts
                .next()
                .unwrap()
                .split(' ')
                .map(|v| v.parse().unwrap())
                .collect();
            Row { kind, args, vals }
        })
        .collect()
}

fn num(s: &str) -> f64 {
    s.parse().unwrap_or_else(|_| panic!("not a number: {s}"))
}

fn close(a: f64, b: f64, rel: f64, abs: f64) -> bool {
    (a - b).abs() <= abs + rel * b.abs()
}

fn counts(args: &str) -> Vec<u32> {
    args.split(' ').map(|v| v.parse().unwrap()).collect()
}

fn reals(args: &str) -> Vec<f64> {
    args.split(' ').map(|v| v.parse().unwrap()).collect()
}

#[test]
fn replay_oracle_rows() {
    let mut seen = 0;
    for r in rows() {
        let a = &r.args;
        let v = &r.vals;
        match r.kind.as_str() {
            "beta_cdf" => {
                let got = beta_cdf(num(&a[0]), num(&a[1]), num(&a[2]))
                    .unwrap_or_else(|e| panic!("{a:?} {e}"));
                assert!(close(got, v[0], 1e-9, 1e-14), "{a:?} {got} {}", v[0]);
            }
            "beta_quantile" => {
                let got = beta_quantile(num(&a[0]), num(&a[1]), num(&a[2])).unwrap();
                assert!(close(got, v[0], 1e-12, 1e-14), "{a:?} {got} {}", v[0]);
            }
            "bayes" => {
                let [lo, hi] = fraction_interval_bayes(
                    a[0].parse().unwrap(),
                    a[1].parse().unwrap(),
                    num(&a[2]),
                    num(&a[3]),
                    num(&a[4]),
                )
                .unwrap();
                assert!(
                    close(lo, v[0], 1e-11, 1e-14) && close(hi, v[1], 1e-11, 1e-14),
                    "{a:?}"
                );
            }
            "median" => {
                let got = fraction_median_bayes(
                    a[0].parse().unwrap(),
                    a[1].parse().unwrap(),
                    num(&a[2]),
                    num(&a[3]),
                )
                .unwrap();
                assert!(close(got, v[0], 1e-11, 1e-14), "{a:?}");
            }
            "exact" | "wilson" => {
                let (k, n, cl) = (a[0].parse().unwrap(), a[1].parse().unwrap(), num(&a[2]));
                let [lo, hi] = if r.kind == "exact" {
                    fraction_interval_exact(k, n, cl).unwrap()
                } else {
                    fraction_interval_wilson(k, n, cl).unwrap()
                };
                assert!(
                    close(lo, v[0], 1e-10, 1e-14) && close(hi, v[1], 1e-10, 1e-14),
                    "{a:?} {lo} {hi}"
                );
            }
            "cash" => {
                let got = cash(&counts(&a[0]), &reals(&a[1])).unwrap();
                assert!(close(got, v[0], 1e-13, 1e-13));
            }
            "cstat" => {
                let got = cstat(&counts(&a[0]), &reals(&a[1])).unwrap();
                assert!(close(got, v[0], 1e-13, 1e-13));
            }
            "cstat_expected" => {
                let [m, var] = cstat_expected(&[num(&a[0])]).unwrap();
                assert!(
                    close(m, v[0], 1e-9, 1e-12) && close(var, v[1], 1e-9, 1e-12),
                    "{a:?} {m} {var}"
                );
            }
            "wstat" => {
                let got = wstat(&counts(&a[0]), &counts(&a[1]), num(&a[2]), &reals(&a[3])).unwrap();
                assert!(close(got, v[0], 1e-12, 1e-12), "{got} {}", v[0]);
            }
            other => panic!("unknown kind {other}"),
        }
        seen += 1;
    }
    assert!(seen >= 40);
}

/// Cameron (2011), Table 1, row n = 10 (`read: direct`), within 0.0006.
#[test]
fn cameron_table_1_row_10() {
    let lows = [
        0.016, 0.065, 0.128, 0.199, 0.275, 0.356, 0.441, 0.531, 0.627, 0.730, 0.846,
    ];
    let highs = [
        0.154, 0.270, 0.373, 0.469, 0.559, 0.644, 0.725, 0.801, 0.872, 0.935, 0.984,
    ];
    for k in 0_u32..=10 {
        let [lo, hi] = fraction_interval_bayes(k, 10, 0.683_f64, 1.0, 1.0).unwrap();
        let i = usize::try_from(k).unwrap();
        assert!((lo - lows[i]).abs() < 6e-4, "k={k} lo={lo}");
        assert!((hi - highs[i]).abs() < 6e-4, "k={k} hi={hi}");
    }
}

#[test]
fn beta_identities() {
    for &x in &[0.01_f64, 0.2, 0.5, 0.77, 0.99] {
        assert!((beta_cdf(x, 1.0, 1.0).unwrap() - x).abs() < 1e-14);
        for &(a, b) in &[(2.0_f64, 3.0_f64), (0.5, 7.5), (40.0, 12.0)] {
            let v = beta_cdf(x, a, 1.0).unwrap();
            assert!(
                (v - x.powf(a)).abs() <= 1e-13 * x.powf(a) + 1e-300,
                "{x} {a}"
            );
            let s = beta_cdf(x, a, b).unwrap() + beta_cdf(1.0 - x, b, a).unwrap();
            assert!((s - 1.0).abs() < 1e-13, "{x} {a} {b}");
        }
    }
    assert_eq!(
        beta_cdf(0.0_f64, 2.0, 3.0).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        beta_cdf(1.0_f64, 2.0, 3.0).unwrap().to_bits(),
        1.0_f64.to_bits()
    );
}

/// For whole `a` and `b`, `I_x(a, b)` is the binomial tail P(K >= a) of a + b - 1 trials.
#[test]
fn beta_equals_binomial_tail() {
    for &(a, b) in &[(1_u32, 1_u32), (2, 5), (7, 3), (10, 10), (25, 4)] {
        let n = a + b - 1;
        for &x in &[0.1_f64, 0.35, 0.5, 0.8] {
            let mut tail = 0.0_f64;
            let mut coef = 1.0_f64; // C(n, 0)
            for j in 0..=n {
                if j >= a {
                    tail += coef
                        * x.powi(i32::try_from(j).unwrap())
                        * (1.0 - x).powi(i32::try_from(n - j).unwrap());
                }
                coef = coef * f64::from(n - j) / f64::from(j + 1);
            }
            let got = beta_cdf(x, f64::from(a), f64::from(b)).unwrap();
            assert!((got - tail).abs() < 1e-13, "{a} {b} {x} {got} {tail}");
        }
    }
}

#[test]
fn quantile_inverts_cdf() {
    for &(a, b) in &[(1.0_f64, 1.0_f64), (3.0, 8.0), (0.5, 0.5), (60.0, 40.0)] {
        for &p in &[0.001_f64, 0.025, 0.3, 0.5, 0.9, 0.999] {
            let x = beta_quantile(p, a, b).unwrap();
            let back = beta_cdf(x, a, b).unwrap();
            assert!((back - p).abs() < 1e-12, "{a} {b} {p} {back}");
        }
    }
    // f32 works too.
    let x = beta_quantile(0.5_f32, 2.0, 2.0).unwrap();
    assert!((x - 0.5).abs() < 1e-5);
}

#[test]
fn quantile_below_smallest_normal_is_no_value() {
    assert!(matches!(
        beta_quantile(1e-200_f64, 0.5, 1.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn exchange_of_k_and_n_minus_k() {
    for &(k, n) in &[(0_u32, 7_u32), (2, 9), (5, 10), (13, 20)] {
        for &cl in &[0.683_f64, 0.95] {
            let b = fraction_interval_bayes(k, n, cl, 0.5, 0.5).unwrap();
            let c = fraction_interval_bayes(n - k, n, cl, 0.5, 0.5).unwrap();
            assert!((b[0] - (1.0 - c[1])).abs() < 1e-12 && (b[1] - (1.0 - c[0])).abs() < 1e-12);
            let e = fraction_interval_exact(k, n, cl).unwrap();
            let f = fraction_interval_exact(n - k, n, cl).unwrap();
            assert!((e[0] - (1.0 - f[1])).abs() < 1e-12 && (e[1] - (1.0 - f[0])).abs() < 1e-12);
            let w = fraction_interval_wilson(k, n, cl).unwrap();
            let v = fraction_interval_wilson(n - k, n, cl).unwrap();
            assert!((w[0] - (1.0 - v[1])).abs() < 1e-12 && (w[1] - (1.0 - v[0])).abs() < 1e-12);
        }
    }
}

#[test]
fn exact_contains_uniform_bayes() {
    for n in 1_u32..=30 {
        for k in 0..=n {
            for &cl in &[0.683_f64, 0.9, 0.99] {
                let e = fraction_interval_exact(k, n, cl).unwrap();
                let b = fraction_interval_bayes(k, n, cl, 1.0, 1.0).unwrap();
                assert!(e[0] <= b[0] + 1e-12 && b[1] <= e[1] + 1e-12, "{k} {n} {cl}");
                assert!(0.0 <= e[0] && e[0] <= e[1] && e[1] <= 1.0);
            }
        }
    }
}

#[test]
fn exact_coverage_is_at_least_cl() {
    let cl = 0.683_f64;
    for n in 1_u32..=12 {
        let ints: Vec<[f64; 2]> = (0..=n)
            .map(|k| fraction_interval_exact(k, n, cl).unwrap())
            .collect();
        for step in 1_u32..100 {
            let p = f64::from(step) / 100.0;
            let mut cover = 0.0_f64;
            let mut coef = 1.0_f64;
            for k in 0..=n {
                let pk = coef
                    * p.powi(i32::try_from(k).unwrap())
                    * (1.0 - p).powi(i32::try_from(n - k).unwrap());
                let iv = ints[usize::try_from(k).unwrap()];
                if iv[0] <= p && p <= iv[1] {
                    cover += pk;
                }
                coef = coef * f64::from(n - k) / f64::from(k + 1);
            }
            assert!(cover >= cl - 1e-9, "n={n} p={p} cover={cover}");
        }
    }
}

#[test]
fn wilson_properties() {
    let cl = 0.9_f64;
    let z = z_from_p((1.0 - cl) / 2.0).unwrap();
    for &(k, n) in &[(0_u32, 10_u32), (3, 10), (10, 10), (50, 400)] {
        let [lo, hi] = fraction_interval_wilson(k, n, cl).unwrap();
        let nn = f64::from(n);
        for p in [lo, hi] {
            let r = (f64::from(k) / nn - p).powi(2) - z * z * p * (1.0 - p) / nn;
            assert!(r.abs() < 1e-12, "{k} {n} {p} {r}");
        }
    }
    let [lo, hi] = fraction_interval_wilson(0, 10, cl).unwrap();
    assert_eq!(lo.to_bits(), 0.0_f64.to_bits());
    assert!((hi - z * z / (10.0 + z * z)).abs() < 1e-14);
    let [_, hi] = fraction_interval_wilson(10, 10, cl).unwrap();
    assert_eq!(hi.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn cash_relations() {
    let counts = [3_u32, 0, 12, 5];
    let model = [2.5_f64, 1.25, 9.0, 6.5];
    let c = cash(&counts, &model).unwrap();
    let s = cstat(&counts, &model).unwrap();
    let shift: f64 = counts
        .iter()
        .filter(|&&n| n > 0)
        .map(|&n| 2.0 * (f64::from(n) * f64::from(n).ln() - f64::from(n)))
        .sum();
    assert!((s - c - shift).abs() < 1e-12);
    assert!(s >= 0.0);
    // One bin: cstat is the square of the likelihood-ratio significance.
    for &(n, m) in &[(7_u32, 4.0_f64), (1, 3.5), (30, 31.0)] {
        let z = lr_discovery_z(n, m).unwrap();
        assert!((cstat(&[n], &[m]).unwrap() - z * z).abs() < 1e-12);
    }
    // A bin with a zero count adds 2 m.
    assert!((cstat(&[0, 0], &[1.0_f64, 0.5]).unwrap() - 3.0).abs() < 1e-15);
    assert!((cash(&[0], &[2.0_f64]).unwrap() - 4.0).abs() < 1e-15);
    assert!(matches!(cash(&[1], &[0.0_f64]), Err(Error::NoValue { .. })));
    assert!(matches!(
        cstat(&[1], &[0.0_f64]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn cstat_expected_large_model() {
    let [mean, var] = cstat_expected(&[10000.0_f64]).unwrap();
    assert!((mean - 1.0).abs() < 1e-4 && (var - 2.0).abs() < 1e-3);
    let [m2, v2] = cstat_expected(&[10000.0_f64, 10000.0]).unwrap();
    assert!((m2 - 2.0 * mean).abs() < 1e-12 && (v2 - 2.0 * var).abs() < 1e-12);
}

#[test]
fn wstat_single_bin_forms() {
    let tau = 2.0_f64;
    // n_on = 0.
    let w = wstat(&[0], &[6], tau, &[1.5]).unwrap();
    assert!((w - 2.0 * (1.5 + 6.0 * ((1.0 + tau) / tau).ln())).abs() < 1e-12);
    // n_off = 0 and s <= n_on / (1 + tau).
    let w = wstat(&[9], &[0], tau, &[2.0]).unwrap();
    assert!((w - 2.0 * (9.0 * (1.0 + tau).ln() - tau * 2.0)).abs() < 1e-12);
    // n_off = 0 and s above that: the cstat term of n_on and s.
    let w = wstat(&[9], &[0], tau, &[5.0]).unwrap();
    assert!((w - cstat(&[9], &[5.0]).unwrap()).abs() < 1e-12);
    // s = 0: the square of li_ma_z with alpha = 1 / tau.
    let w = wstat(&[12], &[10], tau, &[0.0]).unwrap();
    let z = li_ma_z(12, 10, 1.0 / tau).unwrap();
    assert!((w - z * z).abs() < 1e-12);
    // The sum of onoff_q.
    let w = wstat(&[10, 3], &[20, 4], tau, &[3.0, 1.0]).unwrap();
    let q = onoff_q(10, 20, tau, 3.0).unwrap() + onoff_q(3, 4, tau, 1.0).unwrap();
    assert!((w - q).abs() < 1e-14);
}

fn invalid_name<T: core::fmt::Debug>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("not an input error: {other:?}"),
    }
}

#[test]
fn invalid_beta_inputs() {
    assert_eq!(invalid_name(beta_cdf(1.5_f64, 1.0, 1.0)), "x");
    assert_eq!(invalid_name(beta_cdf(0.5_f64, 0.0, 1.0)), "a");
    assert_eq!(invalid_name(beta_cdf(0.5_f64, 1.0, 2_000_001.0)), "b");
    assert_eq!(invalid_name(beta_quantile(1.0_f64, 1.0, 1.0)), "p");
    assert_eq!(invalid_name(beta_quantile(0.5_f64, f64::NAN, 1.0)), "a");
    assert_eq!(
        invalid_name(fraction_interval_bayes(1, 0, 0.9_f64, 1.0, 1.0)),
        "n"
    );
    assert_eq!(
        invalid_name(fraction_interval_bayes(
            1_000_001, 1_000_001, 0.9_f64, 1.0, 1.0
        )),
        "n"
    );
    assert_eq!(
        invalid_name(fraction_interval_bayes(5, 4, 0.9_f64, 1.0, 1.0)),
        "k"
    );
    assert_eq!(
        invalid_name(fraction_interval_bayes(1, 4, 1.0_f64, 1.0, 1.0)),
        "cl"
    );
    assert_eq!(
        invalid_name(fraction_interval_bayes(1, 4, 0.9_f64, 0.0, 1.0)),
        "prior_a"
    );
    assert_eq!(
        invalid_name(fraction_interval_bayes(1, 4, 0.9_f64, 1.0, 1_000_001.0)),
        "prior_b"
    );
    assert_eq!(
        invalid_name(fraction_median_bayes(1, 4, -1.0_f64, 1.0)),
        "prior_a"
    );
    assert_eq!(invalid_name(fraction_interval_exact(1, 4, 0.0_f64)), "cl");
    assert_eq!(invalid_name(fraction_interval_wilson(9, 4, 0.5_f64)), "k");
}

#[test]
fn invalid_cash_inputs() {
    assert_eq!(invalid_name(cash(&[1_000_001], &[1.0_f64])), "counts");
    assert_eq!(invalid_name(cash(&[1, 2], &[1.0_f64])), "model");
    assert_eq!(invalid_name(cash::<f64>(&[], &[])), "counts");
    assert_eq!(invalid_name(cash(&[1], &[1.0e7 + 1.0_f64])), "model");
    assert_eq!(invalid_name(cstat(&[1], &[-1.0_f64])), "model");
    assert_eq!(invalid_name(cstat_expected(&[0.0_f64])), "model");
    assert_eq!(invalid_name(cstat_expected(&[900_001.0_f64])), "model");
    assert_eq!(invalid_name(cstat_expected::<f64>(&[])), "model");
    assert_eq!(
        invalid_name(wstat(&[1], &[1, 2], 1.0_f64, &[0.0])),
        "off_counts"
    );
    assert_eq!(invalid_name(wstat(&[1], &[1], 0.0_f64, &[0.0])), "tau");
    assert_eq!(invalid_name(wstat(&[1], &[1], 1.0_f64, &[-0.5])), "s");
    assert_eq!(
        invalid_name(wstat(&[1], &[1], 1.0_f64, &[0.0, 1.0])),
        "model_signal"
    );
}
