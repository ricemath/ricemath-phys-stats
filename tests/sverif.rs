//! SVERIF-2 checks: fresh oracle points, edges and properties of the dod.md statements.

#![cfg_attr(rustfmt, rustfmt::skip)]

mod common;

use ricemath_phys_stats::*;
use std::collections::BTreeSet;

fn fresh_rows<T: Float>() -> Vec<common::Case> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .expect("fresh oracle points must be generated");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    let typ = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("type\t"))
        .filter_map(|line| {
            let (row_type, row) = line.split_once('\t').expect("typed fresh row");
            assert!(matches!(row_type, "f64" | "f32"));
            (row_type == typ).then(|| common::parse_row(row).unwrap())
        })
        .collect()
}

fn rel_close(y: f64, o: f64, k: f64) -> bool {
    (y - o).abs() <= k * f64::EPSILON * o.abs().max(f64::MIN_POSITIVE)
}

fn fresh_replay<T: Float>() {
    let rows = fresh_rows::<T>();
    let fixtures = common::cases::<T>().unwrap().1;
    let names: BTreeSet<_> = fixtures.iter().map(|c| c.function.as_str()).collect();
    assert_eq!(names.len(), 30);
    assert_eq!(names, rows.iter().map(|c| c.function.as_str()).collect());
    for name in names {
        let function_rows: Vec<_> = rows.iter().filter(|c| c.function == name).collect();
        let inputs: BTreeSet<_> = function_rows.iter().map(|c| c.label.as_str()).collect();
        assert!(
            inputs.len() >= 3,
            "{name}: at least three fresh cases required"
        );
        for row in &function_rows {
            assert_eq!(row.error, "-", "fresh cases must exercise numerical values");
            let fresh: Vec<_> = (0..5).map(|i| row.arg::<T>(i).to_f64().to_bits()).collect();
            for fixture in fixtures.iter().filter(|c| c.function == name) {
                let existing: Vec<_> = (0..5)
                    .map(|i| fixture.arg::<T>(i).to_f64().to_bits())
                    .collect();
                assert_ne!(fresh, existing, "{name}: fresh input duplicates fixture");
            }
        }
        let report = common::replay_cases::<T, _>("fresh_points.tsv", &rows, name, |c| {
            let f = |i| c.arg::<T>(i);
            let n = |i| c.count(i);
            let got: Vec<T> = match c.function.as_str() {
                "normal_sf" => vec![normal_sf(f(0)).unwrap()],
                "normal_cdf" => vec![normal_cdf(f(0)).unwrap()],
                "z_from_p" => vec![z_from_p(f(0)).unwrap()],
                "poisson_pmf" => vec![poisson_pmf(n(0), f(1)).unwrap()],
                "poisson_cdf" => vec![poisson_cdf(n(0), f(1)).unwrap()],
                "poisson_sf" => vec![poisson_sf(n(0), f(1)).unwrap()],
                "upper_limit" => vec![upper_limit(n(0), f(1)).unwrap()],
                "lower_limit" => vec![lower_limit(n(0), f(1)).unwrap()],
                "central_interval" => central_interval(n(0), f(1)).unwrap().to_vec(),
                "asimov_discovery_z" => vec![asimov_discovery_z(f(0), f(1)).unwrap()],
                "asimov_discovery_z_unc" => vec![asimov_discovery_z_unc(f(0), f(1), f(2)).unwrap()],
                "asimov_exclusion_z" => vec![asimov_exclusion_z(f(0), f(1)).unwrap()],
                "discovery_p_value" => discovery_p_value(n(0), f(1)).unwrap().to_vec(),
                "lr_discovery_z" => vec![lr_discovery_z(n(0), f(1)).unwrap()],
                "cls_values" => cls_values(n(0), f(1), f(2)).unwrap().to_vec(),
                "cls_upper_limit" => vec![cls_upper_limit(n(0), f(1), f(2)).unwrap()],
                "p_value_from_q" => p_value_from_q(f(0)).unwrap().to_vec(),
                "p_value_q_tilde" => p_value_q_tilde(f(0), f(1)).unwrap().to_vec(),
                "cls_from_q" => vec![cls_from_q(f(0), f(1)).unwrap()],
                "li_ma_z" => vec![li_ma_z(n(0), n(1), f(2)).unwrap()],
                "onoff_profile_b" => vec![onoff_profile_b(n(0), n(1), f(2), f(3)).unwrap()],
                "onoff_q" => vec![onoff_q(n(0), n(1), f(2), f(3)).unwrap()],
                "gross_vitells_p_global" => vec![gross_vitells_p_global(f(0), f(1), f(2)).unwrap()],
                "trials_factor" => vec![trials_factor(f(0), f(1), f(2)).unwrap()],
                "discovery_count" => common::counts(&[discovery_count(f(0), f(1)).unwrap()]),
                "cls_expected_limits" => cls_expected_limits(f(0), f(1)).unwrap().to_vec(),
                "fc_acceptance" => common::counts(&fc_acceptance(f(0), f(1), f(2)).unwrap()),
                "fc_interval" => fc_interval(n(0), f(1), f(2), f(3), f(4)).unwrap().to_vec(),
                "expected_cls_limit" => vec![expected_cls_limit(f(0), f(1), f(2)).unwrap()],
                "sidak_p_global" => vec![sidak_p_global(f(0), f(1)).unwrap()],
                other => panic!("unknown function {other}"),
            };
            Ok(got)
        })
        .unwrap();
        assert_eq!(report.rows, function_rows.len());
        // The oracle supplies route S but no X for these four functions.
        if !matches!(
            name,
            "fc_acceptance" | "onoff_profile_b" | "onoff_q" | "cls_expected_limits"
        ) {
            assert!(report.x_rows > 0, "{name}: route X must be exercised");
        }
    }
}

/// Given fresh f64 rows, replay every component through the shared route O and X checks.
#[test]
fn fresh_points_f64() {
    fresh_replay::<f64>();
}

/// Given inputs rounded to f32, compare against their own oracle and model-derived bounds.
#[test]
fn fresh_points_f32() {
    fresh_replay::<f32>();
}

/// D7.4: every one of the 30 functions has rows in both fixture files.
#[test]
fn d7_4_fixture_rows_per_function() {
    let names = |v: Vec<common::Case>| v.into_iter().map(|c| c.function).collect::<BTreeSet<_>>();
    let a = names(common::cases::<f64>().unwrap().1);
    let b = names(common::cases::<f32>().unwrap().1);
    assert_eq!(a.len(), 30);
    assert_eq!(a, b);
}

/// D1.2 and D3.1: the constants and the range end of the count.
#[test]
fn d1_2_constants_and_count_end() {
    assert_eq!(MAX_COUNT, 1_000_000);
    assert_eq!(MAX_MEAN, 10_000_000);
    assert!(poisson_cdf(MAX_COUNT, 5.0_f64).is_ok());
    assert!(matches!(poisson_cdf(MAX_COUNT + 1, 5.0_f64), Err(Error::InvalidInput { name: "n", .. }) ));
    assert!(poisson_cdf(3, f64::from(MAX_MEAN)).is_ok());
    assert!(poisson_cdf(3, f64::from(MAX_MEAN) + 1.0).is_err());
}

/// D3.8: the first bad argument is named (the other NaN cases are in the table test below).
#[test]
fn d3_first_bad_argument_named() {
    let r = asimov_discovery_z(f64::NAN, f64::NAN);
    assert!(matches!(r, Err(Error::InvalidInput { name: "s", .. })));
}

/// D3.4, D3.5: infinities of the normal functions and the smallest normal `p` of `z_from_p`.
#[test]
fn d3_range_ends() {
    assert_eq!(normal_sf(f64::INFINITY).unwrap(), 0.0);
    assert_eq!(normal_cdf(f64::INFINITY).unwrap(), 1.0);
    assert_eq!(normal_sf(f64::NEG_INFINITY).unwrap(), 1.0);
    assert!(z_from_p(f64::MIN_POSITIVE).is_ok());
    assert!(z_from_p(f64::MIN_POSITIVE / 2.0).is_err());
}

/// D4.1 and D4.2: tails are monotone, sum to one, and `z_from_p` inverts `normal_sf`.
#[test]
fn d4_normal_properties() {
    let mut prev = 2.0;
    let mut z = -2.0_f64; // below -2 the round trip through sf near 1 loses digits by conditioning
    while z <= 8.0 {
        let sf = normal_sf(z).unwrap();
        assert!(sf < prev);
        prev = sf;
        assert!((sf + normal_cdf(z).unwrap() - 1.0).abs() <= 2.0 * f64::EPSILON);
        assert!(rel_close(normal_sf(-z).unwrap(), normal_cdf(z).unwrap(), 8.0 ));
        let back = z_from_p(sf).unwrap();
        assert!((back - z).abs() <= 1e-9 * z.abs().max(1.0), "z {z} back {back}" );
        z += 0.0371;
    }
}

/// D4.3 and D4.4: closure of the Poisson sums.
#[test]
fn d4_poisson_closure() {
    for (n, mu) in [(0_u32, 0.4_f64), (5, 4.4), (40, 33.3), (200, 190.5)] {
        let s: f64 = (0..=n).map(|k| poisson_pmf(k, mu).unwrap()).sum();
        let c = poisson_cdf(n, mu).unwrap();
        assert!((s - c).abs() <= 1e-13 * c.max(1e-300), "n {n} mu {mu}: {s} vs {c}" );
        assert!((c + poisson_sf(n + 1, mu).unwrap() - 1.0).abs() <= 4.0 * f64::EPSILON);
        assert_eq!(poisson_sf(0, mu).unwrap(), 1.0);
    }
    assert_eq!(poisson_pmf(0, 0.0_f64).unwrap(), 1.0);
    assert_eq!(poisson_pmf(3, 0.0_f64).unwrap(), 0.0);
}

/// D4.5 and D4.6: limits at n = 0, order and round trip.
#[test]
fn d4_limits() {
    for cl in [0.5_f64, 0.9, 0.9973] {
        assert_eq!(lower_limit(0, cl).unwrap(), 0.0);
        assert!(rel_close(upper_limit(0, cl).unwrap(), -(1.0 - cl).ln(), 16.0 ));
        for n in [1_u32, 7, 60] {
            let (lo, up) = (lower_limit(n, cl).unwrap(), upper_limit(n, cl).unwrap());
            assert!(lo <= f64::from(n) && f64::from(n) <= up);
            assert!((poisson_cdf(n, up).unwrap() - (1.0 - cl)).abs() < 1e-12);
            assert!((poisson_sf(n, lo).unwrap() - (1.0 - cl)).abs() < 1e-12);
        }
    }
}

/// D4.8 and D2.7: Asimov limit s << b and no cancellation for tiny s/b.
#[test]
fn d4_asimov_limits() {
    let (s, b) = (1e-6_f64, 1.0_f64);
    assert!((asimov_discovery_z(s, b).unwrap() / (s / b.sqrt()) - 1.0).abs() < 1e-5);
    assert!((asimov_exclusion_z(s, b).unwrap() / (s / b.sqrt()) - 1.0).abs() < 1e-5);
    let z0 = asimov_discovery_z(3.0_f64, 2.0).unwrap();
    let u0 = asimov_discovery_z_unc(3.0_f64, 2.0, 0.0).unwrap();
    assert!(rel_close(u0, z0, 16.0));
    assert!(asimov_discovery_z_unc(3.0_f64, 2.0, 0.5).unwrap() < z0);
}

/// D1.10: the shared replay helper runs a fixture function.
#[test]
fn d1_10_replay() {
    let r = common::replay::<f64, _>("normal_sf", |c| Ok(vec![normal_sf(c.arg(0))?]));
    assert!(r.unwrap().rows > 0);
}

// ---- SVERIF fix 2: table-driven edge, error and property tests for all 30 functions ----

/// One function: its name, base counts, the names of its counts, base floats and their names.
struct Spec { f: &'static str, counts: &'static [u32], cnames: &'static [&'static str], floats: &'static [f64], fnames: &'static [&'static str] }

const fn sp(f: &'static str, counts: &'static [u32], cnames: &'static [&'static str], floats: &'static [f64], fnames: &'static [&'static str]) -> Spec {
    Spec { f, counts, cnames, floats, fnames }
}

const SPECS: [Spec; 30] = [
    sp("normal_sf", &[], &[], &[0.5], &["z"]),
    sp("normal_cdf", &[], &[], &[0.5], &["z"]),
    sp("z_from_p", &[], &[], &[0.5], &["p"]),
    sp("poisson_pmf", &[3], &["n"], &[2.0], &["mu"]),
    sp("poisson_cdf", &[3], &["n"], &[2.0], &["mu"]),
    sp("poisson_sf", &[3], &["n"], &[2.0], &["mu"]),
    sp("upper_limit", &[3], &["n"], &[0.9], &["cl"]),
    sp("lower_limit", &[3], &["n"], &[0.9], &["cl"]),
    sp("central_interval", &[3], &["n"], &[0.9], &["cl"]),
    sp("discovery_p_value", &[5], &["n"], &[2.0], &["b"]),
    sp("lr_discovery_z", &[5], &["n"], &[2.0], &["b"]),
    sp("discovery_count", &[], &[], &[2.0, 3.0], &["b", "z"]),
    sp("cls_values", &[3], &["n"], &[1.0, 2.0], &["s", "b"]),
    sp("cls_upper_limit", &[3], &["n"], &[2.0, 0.95], &["b", "cl"]),
    sp("cls_expected_limits", &[], &[], &[2.0, 0.95], &["b", "cl"]),
    sp("asimov_discovery_z", &[], &[], &[1.0, 2.0], &["s", "b"]),
    sp("asimov_discovery_z_unc", &[], &[], &[1.0, 2.0, 0.5], &["s", "b", "sigma_b"]),
    sp("asimov_exclusion_z", &[], &[], &[1.0, 2.0], &["s", "b"]),
    sp("p_value_from_q", &[], &[], &[1.0], &["q"]),
    sp("p_value_q_tilde", &[], &[], &[1.0, 1.0], &["q", "mu_over_sigma"]),
    sp("cls_from_q", &[], &[], &[1.0, 2.0], &["q", "q_asimov"]),
    sp("expected_cls_limit", &[], &[], &[1.0, 0.95, 0.0], &["sigma", "cl", "n_sigma"]),
    sp("fc_acceptance", &[], &[], &[1.0, 1.0, 0.9], &["mu", "b", "cl"]),
    sp("fc_interval", &[3], &["n"], &[1.0, 0.9, 0.5, 10.0], &["b", "cl", "step", "mu_max"]),
    sp("gross_vitells_p_global", &[], &[], &[1.0, 1.0, 1.0], &["q", "n_ref", "q_ref"]),
    sp("trials_factor", &[], &[], &[1.0, 1.0, 1.0], &["q", "n_ref", "q_ref"]),
    sp("sidak_p_global", &[], &[], &[0.1, 2.0], &["p_local", "trials"]),
    sp("li_ma_z", &[5, 10], &["n_on", "n_off"], &[0.5], &["alpha"]),
    sp("onoff_profile_b", &[5, 10], &["n_on", "n_off"], &[1.0, 1.0], &["tau", "s"]),
    sp("onoff_q", &[5, 10], &["n_on", "n_off"], &[1.0, 1.0], &["tau", "s"]),
];

fn spec(f: &str) -> &'static Spec {
    SPECS.iter().find(|s| s.f == f).unwrap()
}

/// Calls the function `f` with counts `c` and floats `x` (converted to `T`); the value is dropped.
fn call<T: Float>(f: &str, c: &[u32], x: &[f64]) -> Result<(), Error> {
    let t = |i: usize| T::from_f64(x[i]);
    match f {
        "normal_sf" => normal_sf(t(0)).map(drop),
        "normal_cdf" => normal_cdf(t(0)).map(drop),
        "z_from_p" => z_from_p(t(0)).map(drop),
        "poisson_pmf" => poisson_pmf(c[0], t(0)).map(drop),
        "poisson_cdf" => poisson_cdf(c[0], t(0)).map(drop),
        "poisson_sf" => poisson_sf(c[0], t(0)).map(drop),
        "upper_limit" => upper_limit(c[0], t(0)).map(drop),
        "lower_limit" => lower_limit(c[0], t(0)).map(drop),
        "central_interval" => central_interval(c[0], t(0)).map(drop),
        "discovery_p_value" => discovery_p_value(c[0], t(0)).map(drop),
        "lr_discovery_z" => lr_discovery_z(c[0], t(0)).map(drop),
        "discovery_count" => discovery_count(t(0), t(1)).map(drop),
        "cls_values" => cls_values(c[0], t(0), t(1)).map(drop),
        "cls_upper_limit" => cls_upper_limit(c[0], t(0), t(1)).map(drop),
        "cls_expected_limits" => cls_expected_limits(t(0), t(1)).map(drop),
        "asimov_discovery_z" => asimov_discovery_z(t(0), t(1)).map(drop),
        "asimov_discovery_z_unc" => asimov_discovery_z_unc(t(0), t(1), t(2)).map(drop),
        "asimov_exclusion_z" => asimov_exclusion_z(t(0), t(1)).map(drop),
        "p_value_from_q" => p_value_from_q(t(0)).map(drop),
        "p_value_q_tilde" => p_value_q_tilde(t(0), t(1)).map(drop),
        "cls_from_q" => cls_from_q(t(0), t(1)).map(drop),
        "expected_cls_limit" => expected_cls_limit(t(0), t(1), t(2)).map(drop),
        "fc_acceptance" => fc_acceptance(t(0), t(1), t(2)).map(drop),
        "fc_interval" => fc_interval(c[0], t(0), t(1), t(2), t(3)).map(drop),
        "gross_vitells_p_global" => gross_vitells_p_global(t(0), t(1), t(2)).map(drop),
        "trials_factor" => trials_factor(t(0), t(1), t(2)).map(drop),
        "sidak_p_global" => sidak_p_global(t(0), t(1)).map(drop),
        "li_ma_z" => li_ma_z(c[0], c[1], t(0)).map(drop),
        "onoff_profile_b" => onoff_profile_b(c[0], c[1], t(0), t(1)).map(drop),
        "onoff_q" => onoff_q(c[0], c[1], t(0), t(1)).map(drop),
        other => panic!("unknown function {other}"),
    }
}

/// The call of `s` with float `i` replaced by `v`.
fn with_float<T: Float>(s: &Spec, i: usize, v: f64) -> Result<(), Error> {
    let mut x = s.floats.to_vec();
    x[i] = v;
    call::<T>(s.f, s.counts, &x)
}

/// The call of `s` with count `i` replaced by `v`.
fn with_count<T: Float>(s: &Spec, i: usize, v: u32) -> Result<(), Error> {
    let mut c = s.counts.to_vec();
    c[i] = v;
    call::<T>(s.f, &c, s.floats)
}

fn names_arg(r: Result<(), Error>, want: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if name == want)
}

/// Floats for which infinity and a negative value are accepted (D3.4, D3.5).
fn allows_any_sign(f: &str, a: &str) -> bool {
    matches!((f, a), ("normal_sf" | "normal_cdf", "z"))
}

fn nan_inf_neg<T: Float>() {
    for s in &SPECS {
        // the base call is valid
        call::<T>(s.f, s.counts, s.floats).unwrap_or_else(|e| panic!("{} base: {e}", s.f));
        for (i, a) in s.fnames.iter().enumerate() {
            assert!(names_arg(with_float::<T>(s, i, f64::NAN), a), "{} NaN {a}", s.f );
            if allows_any_sign(s.f, a) {
                assert!(with_float::<T>(s, i, f64::INFINITY).is_ok(), "{} inf {a}", s.f );
                assert!(with_float::<T>(s, i, f64::NEG_INFINITY).is_ok(), "{} -inf {a}", s.f );
                continue;
            }
            for v in [f64::INFINITY, f64::NEG_INFINITY, -1.0] {
                if v.to_bits() == (-1.0_f64).to_bits() && *a == "n_sigma" {
                    assert!(with_float::<T>(s, i, v).is_ok());
                    continue;
                }
                // a negative value that the argument allows is not tested
                assert!(names_arg(with_float::<T>(s, i, v), a), "{} {v} {a}", s.f);
            }
        }
    }
}

/// D3.3, D3.5, D3.10: NaN, infinity and a negative value name the argument, in f64 and f32.
#[test]
fn d3_nan_inf_negative_all_functions() {
    nan_inf_neg::<f64>();
    nan_inf_neg::<f32>();
}

/// Closed and open ends of the float ranges of `spec/*.yaml`: (function, argument, accepted, rejected).
const FLOAT_ENDS: &[(&str, &str, &[f64], &[f64])] = &[("poisson_pmf", "mu", &[0.0, 1e7], &[10_000_001.0, -1e-3]), ("poisson_cdf", "mu", &[0.0, 1e7], &[10_000_001.0, -1e-3]), ("poisson_sf", "mu", &[0.0, 1e7], &[10_000_001.0, -1e-3]), ("z_from_p", "p", &[0.5, 1.175_494_350_822_287_5e-38], &[0.0, 1.0, 1.0001]), ("upper_limit", "cl", &[0.001, 0.999], &[0.0, 1.0]), ("lower_limit", "cl", &[0.001, 0.999], &[0.0, 1.0]), ("central_interval", "cl", &[0.001, 0.999], &[0.0, 1.0]), ("discovery_p_value", "b", &[1e-3, 1e7], &[0.0, 10_000_001.0]), ("lr_discovery_z", "b", &[1e-3, 1e7], &[0.0, 10_000_001.0]), ("discovery_count", "b", &[1e-3, 1e7], &[0.0, 10_000_001.0]), ("discovery_count", "z", &[1e-3], &[0.0]), ("cls_values", "s", &[0.0], &[-1e-3]), ("cls_values", "b", &[0.0, 1.0], &[-1e-3, 10_000_001.0]), ("cls_upper_limit", "b", &[0.0, 1e7], &[-1e-3, 10_000_001.0]), ("cls_upper_limit", "cl", &[0.001, 0.999], &[0.0, 1.0]), ("cls_expected_limits", "b", &[1e-3, 1e7], &[0.0, 10_000_001.0]), ("cls_expected_limits", "cl", &[0.001, 0.999], &[0.0, 1.0]), ("asimov_discovery_z", "s", &[0.0], &[-1e-3]), ("asimov_discovery_z", "b", &[1e-3], &[0.0]), ("asimov_discovery_z_unc", "sigma_b", &[0.0], &[-1e-3]), ("asimov_exclusion_z", "b", &[1e-3], &[0.0]), ("p_value_from_q", "q", &[0.0], &[-1e-3]), ("p_value_q_tilde", "q", &[0.0], &[-1e-3]), ("p_value_q_tilde", "mu_over_sigma", &[1e-3], &[0.0]), ("cls_from_q", "q", &[0.0], &[-1e-3]), ("expected_cls_limit", "sigma", &[1e-3], &[0.0]), ("expected_cls_limit", "cl", &[0.001, 0.999], &[0.0, 1.0]), ("fc_acceptance", "mu", &[0.0], &[-1e-3]), ("fc_acceptance", "b", &[0.0], &[-1e-3]), ("fc_acceptance", "cl", &[0.001, 0.999], &[0.0, 1.0]), ("fc_interval", "cl", &[0.001, 0.999], &[0.0, 1.0]), ("fc_interval", "step", &[0.5], &[0.0]), ("gross_vitells_p_global", "q", &[0.0], &[-1e-3]), ("trials_factor", "n_ref", &[0.0], &[-1e-3]), ("sidak_p_global", "p_local", &[0.0, 1.0], &[-1e-3, 1.0001]), ("sidak_p_global", "trials", &[1.0], &[0.9999, 0.0]), ("li_ma_z", "alpha", &[1e-3], &[0.0]), ("onoff_profile_b", "tau", &[1e-3], &[0.0]), ("onoff_profile_b", "s", &[0.0], &[-1e-3]), ("onoff_q", "tau", &[1e-3], &[0.0]), ("onoff_q", "s", &[0.0], &[-1e-3]), ];

fn float_ends<T: Float>() {
    for (f, a, ok, bad) in FLOAT_ENDS {
        let s = spec(f);
        let i = s.fnames.iter().position(|n| n == a).unwrap();
        for v in *ok {
            let r = with_float::<T>(s, i, *v);
            assert!(!names_arg(r, a), "{f} {a}={v} must not be InvalidInput({a}): {r:?}" );
        }
        for v in *bad {
            assert!(names_arg(with_float::<T>(s, i, *v), a), "{f} {a}={v}");
        }
    }
}

fn count_ends<T: Float>() {
    for s in &SPECS {
        for (i, a) in s.cnames.iter().enumerate() {
            let r = with_count::<T>(s, i, MAX_COUNT);
            assert!(!names_arg(r, a), "{} {a}=MAX_COUNT: {r:?}", s.f);
            assert!(names_arg(with_count::<T>(s, i, MAX_COUNT + 1), a), "{} {a} past", s.f );
            assert!(names_arg(with_count::<T>(s, i, u32::MAX), a), "{} {a} u32::MAX", s.f );
        }
    }
    // n >= 1 for the p-value and the Z of the counting rows
    assert!(names_arg(with_count::<T>(spec("discovery_p_value"), 0, 0), "n" ));
}

/// D3.1, D3.2, D3.5, D3.6: each range end is accepted and the next value is `InvalidInput`.
#[test]
fn d3_range_ends_all_functions() {
    float_ends::<f64>();
    float_ends::<f32>();
    count_ends::<f64>();
    count_ends::<f32>();
}

/// D3.9: the five causes of `NoValue`, one call each (f64).
#[test]
fn d3_9_no_value_causes() {
    let nv = |r: Result<(), Error>, what: &str| {
        assert!(matches!(r, Err(Error::NoValue { .. })), "{what}: {r:?}");
    };
    // asimov overflow of s / b
    nv(asimov_discovery_z(1e300_f64, 1e-300).map(drop), "asimov s/b overflow");
    // asymptotic denominator below the smallest normal value
    nv(cls_from_q(1e4_f64, 0.0).map(drop), "asymptotic denominator");
    // discovery_count past 10^6
    nv(discovery_count(1e6_f64, 1000.0).map(drop), "discovery_count past 1e6");
    // fc_interval upper end not below mu_max
    nv(fc_interval(60, 0.0_f64, 0.9, 0.5, 1.0).map(drop), "fc_interval mu_max");
    // counting p underflow
    nv(discovery_p_value(MAX_COUNT, 1.0_f64).map(drop), "counting p underflow");
}

/// D4.4: `poisson_cdf` is non-increasing in mu and non-decreasing in n; `pmf(0, mu) = exp(-mu)`.
#[test]
fn d4_4_poisson_monotony() {
    for n in [0_u32, 1, 5, 40, 300] {
        let mut prev = 2.0;
        for k in 0..400 {
            let mu = f64::from(k) * 0.77;
            let c = poisson_cdf(n, mu).unwrap();
            assert!(c <= prev, "n {n} mu {mu}");
            prev = c;
        }
    }
    for mu in [0.0_f64, 0.3, 4.0, 90.0] {
        let mut prev = 0.0;
        for n in 0..300 {
            let c = poisson_cdf(n, mu).unwrap();
            assert!(c >= prev, "mu {mu} n {n}");
            prev = c;
        }
        assert!(rel_close(poisson_pmf(0, mu).unwrap(), (-mu).exp(), 16.0));
    }
}

/// D4.7: monotony and consistency property.
#[test]
fn d4_prop_4_7() {
    for n in [0_u32, 1, 4, 30] {
        for cl in [0.5_f64, 0.9, 0.99] {
            let [lo, up] = central_interval(n, cl).unwrap();
            assert!(lo <= up);
            let p = f64::midpoint(1.0, cl);
            assert!(rel_close(lo, lower_limit(n, p).unwrap(), 64.0));
            assert!(rel_close(up, upper_limit(n, p).unwrap(), 64.0));
        }
    }
}

/// D4.10: monotony and consistency property.
#[test]
fn d4_prop_4_10() {
    let mut prev = 2.0;
    for n in 1..60_u32 {
        let [p, z] = discovery_p_value(n, 3.0_f64).unwrap();
        assert!(p <= prev);
        prev = p;
        assert!((z - z_from_p(p).unwrap()).abs() <= 1e-9 * z.abs().max(1.0));
    }
    let mut prev = 0;
    for k in 1..8 {
        let c = discovery_count(2.0_f64, f64::from(k)).unwrap();
        assert!(c >= prev);
        prev = c;
    }
    let mut prev = 0;
    for k in 1..40 {
        let c = discovery_count(f64::from(k), 3.0_f64).unwrap();
        assert!(c >= prev);
        prev = c;
    }
}

/// D4.11: monotony and consistency property.
#[test]
fn d4_prop_4_11() {
    let mut prev = 2.0;
    for k in 0..30 {
        let s = f64::from(k) * 0.5;
        let [sb_tail, b_tail, cls] = cls_values(6, s, 2.0_f64).unwrap();
        assert!(cls >= sb_tail && cls <= 1.0 && b_tail > 0.0 && b_tail <= 1.0);
        assert!(sb_tail <= prev);
        prev = sb_tail;
    }
    let [sb_tail, _, cls] = cls_values(4, 1.5_f64, 0.0).unwrap();
    assert!(rel_close(cls, sb_tail, 16.0));
}

/// D4.12: monotony and consistency property.
#[test]
fn d4_prop_4_12() {
    for b in [0.5_f64, 3.0, 20.0] {
        let l = cls_expected_limits(b, 0.95_f64).unwrap();
        assert!(l.windows(2).all(|w| w[0] <= w[1]), "{l:?}");
        assert!(l[0] <= l[2] && l[2] <= l[4]);
    }
}

/// D4.13: monotony and consistency property.
#[test]
fn d4_prop_4_13() {
    let mut prev = [0_u32, 0];
    for k in 0..60 {
        let a = fc_acceptance(f64::from(k) * 0.25, 1.0_f64, 0.9).unwrap();
        assert!(a[0] <= a[1] && a[0] >= prev[0] && a[1] >= prev[1]);
        let mu = f64::from(k) * 0.25 + 1.0;
        let cover = poisson_cdf(a[1], mu).unwrap()
            - if a[0] == 0 {
                0.0
            } else {
                poisson_cdf(a[0] - 1, mu).unwrap()
            };
        assert!(cover >= 0.9 - 1e-12, "mu {mu} cover {cover}");
        prev = a;
    }
    let narrow = fc_interval(3, 1.0_f64, 0.68, 0.01, 20.0).unwrap();
    let wide = fc_interval(3, 1.0_f64, 0.95, 0.01, 20.0).unwrap();
    assert!(narrow[0] <= narrow[1] && wide[0] <= narrow[0] && narrow[1] <= wide[1]);
}

/// D4.14: monotony and consistency property.
#[test]
fn d4_prop_4_14() {
    let mut prev = [2.0, -1.0];
    for k in 0..40 {
        let [p, z] = p_value_from_q(f64::from(k) * 0.4).unwrap();
        assert!(p <= prev[0] && z >= prev[1]);
        prev = [p, z];
    }
    let mut prev = 2.0;
    for k in 0..40 {
        let c = cls_from_q(f64::from(k) * 0.4, 4.0_f64).unwrap();
        assert!((0.0..=1.0).contains(&c) && c <= prev);
        prev = c;
    }
    let mut prev = f64::MIN;
    for k in -2..=2 {
        let l = expected_cls_limit(1.0_f64, 0.95, f64::from(k)).unwrap();
        assert!(l > prev);
        prev = l;
    }
}

/// D4.15: monotony and consistency property.
#[test]
fn d4_prop_4_15() {
    assert!(li_ma_z(5, 10, 0.5_f64).unwrap().abs() <= 1e-12);
    assert!(li_ma_z(9, 10, 0.5_f64).unwrap() > 0.0);
    assert!(li_ma_z(2, 10, 0.5_f64).unwrap() < 0.0);
    let mut prev = f64::MIN;
    for n in 0..40 {
        let z = li_ma_z(n, 10, 0.5_f64).unwrap();
        assert!(z >= prev);
        prev = z;
    }
    for s in [0.0_f64, 0.5, 3.0] {
        assert!(onoff_q(8, 10, 2.0, s).unwrap() >= 0.0);
    }
    // best fit s = n_on - n_off / tau = 8 - 5 = 3
    assert!(onoff_q(8, 10, 2.0_f64, 3.0).unwrap().abs() <= 1e-9);
}

/// D4.16: monotony and consistency property.
#[test]
fn d4_prop_4_16() {
    assert!(onoff_profile_b(8, 10, 2.0_f64, 1.0).unwrap() > 0.0);
    let (n_on, s, b0) = (6_u32, 2.0_f64, 3.0_f64);
    let tau = 1e5_f64;
    let n_off = 300_000_u32; // n_off / tau = b0
    let b = onoff_profile_b(n_on, n_off, tau, s).unwrap();
    assert!((b - b0).abs() < 1e-3, "{b}");
}

// ---- SVERIF fix R2 3: doc, citation and scope audit (D1.9, D6.2, D6.4, D6.5) ----

fn repo_text(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The ten modules of the scope list, in the order of the bullets of `PLAN.md`.
const SCOPE_MODULES: [(&str, &str); 10] = [
    ("Gaussian tails", "normal"),
    ("Poisson probabilities", "poisson"),
    ("Classical limits", "limits"),
    ("Asimov significances", "asimov"),
    ("Observed significance", "counting"),
    ("`CLs`", "cls"),
    ("Feldman-Cousins", "fc_poisson"),
    ("Asymptotic profile likelihood", "asymptotic"),
    ("On/off", "onoff"),
    ("Look-elsewhere", "lee"),
];

/// The doc lines and the signature line of the public function `name` in `src/<module>.rs`.
fn fn_item(module: &str, name: &str) -> Option<(String, String)> {
    let text = repo_text(&format!("src/{module}.rs"));
    let lines: Vec<&str> = text.lines().collect();
    let at = lines.iter().position(|l| l.starts_with(&format!("pub fn {name}<")))?;
    let doc: Vec<&str> = lines[..at].iter().rev().take_while(|l| l.starts_with("///") || l.starts_with("#[")).copied().collect();
    Some((doc.join("\n"), lines[at].to_string()))
}

/// The module that holds the function `name`, from the `functions:` line of each spec.
fn spec_functions(module: &str) -> Vec<String> {
    let text = repo_text(&format!("spec/{module}.yaml"));
    let line = text.lines().find(|l| l.starts_with("functions: [")).unwrap_or_else(|| panic!("{module}: no functions line"));
    line.trim_start_matches("functions: [").trim_end_matches(']').split(',').map(|s| s.trim().to_string()).collect()
}

/// D1.9: each of the 10 bullets of the scope list of `PLAN.md` maps to one module with public functions.
#[test]
fn d1_9_scope_bullets_map_to_modules() {
    let plan = repo_text("PLAN.md");
    let start = plan.find("## Scope of release 0.1").expect("scope heading");
    let end = plan[start..].find("Owner rules").expect("end of scope list") + start;
    let bullets: Vec<&str> = plan[start..end].lines().filter(|l| l.starts_with("- ")).collect();
    assert_eq!(bullets.len(), SCOPE_MODULES.len(), "{bullets:?}");
    let mut all = BTreeSet::new();
    for (bullet, (key, module)) in bullets.iter().zip(SCOPE_MODULES) {
        assert!(bullet.contains(key), "bullet {bullet:?} must name {key:?}");
        let names = spec_functions(module);
        assert!(!names.is_empty(), "{module}: no function");
        for n in names {
            assert!(fn_item(module, &n).is_some(), "{module}: `pub fn {n}` missing");
            assert!(all.insert(n.clone()), "{n} in two modules");
        }
    }
    let want: BTreeSet<String> = SPECS.iter().map(|s| s.f.to_string()).collect();
    assert_eq!(all, want);
}

/// D6.2: every function doc states its float choice: all 30 use the caller's type `T: Float`
/// (none computes in a fixed `f64`), and the crate doc states that the functions are generic over `Float`.
#[test]
fn d6_2_each_function_states_float_choice() {
    let lib = repo_text("src/lib.rs");
    assert!(lib.contains("`f32` and `f64`") && lib.contains("generic over the sealed\n//! trait [`Float`]"), "crate doc must state the type choice");
    let mut seen = 0;
    for (_, module) in SCOPE_MODULES {
        for name in spec_functions(module) {
            let (doc, sig) = fn_item(module, &name).unwrap();
            assert!(sig.contains("<T: Float>") && sig.contains("-> Result<"), "{name}: signature must use the caller's type: {sig}");
            assert!(!sig.contains("f64") && !sig.contains("f32"), "{name}: fixed float type in signature");
            assert!(doc.contains("# Usage") && doc.contains("# Errors"), "{name}: usage and errors sections");
            seen += 1;
        }
    }
    assert_eq!(seen, 30);
}

const LOCATOR_MARKERS: [&str; 10] = [" eq.", "eq. (", "equation ", "doi", "arxiv", "§", " pp.", " p. ", "page ", "section "];
const CITED_NAMES: [&str; 9] = ["Feldman", "Cousins", "Cowan", "Cranmer", "Vitells", "Garwood", "Loader", "Li-Ma", "Li and Ma"];

fn doc_lines(path: &str) -> Vec<String> {
    let text = repo_text(path);
    let rust = path.ends_with(".rs");
    text.lines().filter(|l| !rust || l.starts_with("//!") || l.starts_with("///")).map(str::to_string).collect()
}

fn files_in(dir: &str, ext: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(format!("{}/{dir}", env!("CARGO_MANIFEST_DIR")))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(ext))
        .map(|n| format!("{dir}/{n}"))
        .collect();
    v.sort();
    v
}

/// D6.4: the citations of the README match the specs; no spec locator is a paper locator when `read: none`;
/// no doc writes a locator (equation, page, section, DOI) next to a cited author.
#[test]
fn d6_4_citations_match_specs_and_no_locator() {
    let mut cited = 0;
    for module in SCOPE_MODULES.map(|m| m.1) {
        let text = repo_text(&format!("spec/{module}.yaml"));
        let locators: Vec<&str> = text.lines().filter_map(|l| l.trim().strip_prefix("locator:")).map(str::trim).collect();
        let reads: Vec<&str> = text.lines().filter_map(|l| l.trim().strip_prefix("read:")).map(str::trim).collect();
        assert!(!locators.is_empty() && locators.len() == reads.len(), "{module}: citation fields");
        for (loc, read) in locators.iter().zip(&reads) {
            assert!(matches!(*read, "direct" | "via" | "none"), "{module}: read {read}");
            if *read == "none" {
                let low = loc.to_lowercase();
                assert!(*loc == "\"missing\"" || low.contains("route "), "{module}: locator {loc} with read: none");
                assert!(!LOCATOR_MARKERS.iter().any(|m| low.contains(m)), "{module}: locator {loc}");
            }
        }
    }
    let readme = repo_text("README.md");
    let tail = &readme[readme.find("## Citations and licence").expect("citations section")..];
    for line in tail.lines().filter(|l| l.starts_with("- ") && l.contains("](spec/")) {
        let surname = line[2..].split(',').next().unwrap();
        let year = line.split_once('(').and_then(|(_, r)| r.split_once(')')).unwrap().0;
        let file = line.split_once("](").unwrap().1.split(')').next().unwrap();
        let spec_text = repo_text(file);
        let first = spec_text.lines().filter(|l| l.contains("source:")).collect::<Vec<_>>().join("\n");
        assert!(first.contains(surname) && first.contains(&format!("({year})")), "{line}: not in {file}");
        cited += 1;
    }
    assert_eq!(cited, 8);
    let mut paths: Vec<String> = files_in("src", ".rs");
    paths.extend(files_in("docs", ".md"));
    paths.extend(files_in("docs/guide", ".md"));
    paths.push("README.md".to_string());
    for path in paths {
        for line in doc_lines(&path) {
            if CITED_NAMES.iter().any(|n| line.contains(n)) {
                let low = line.to_lowercase();
                assert!(!LOCATOR_MARKERS.iter().any(|m| low.contains(m)), "{path}: locator next to a cited author: {line}");
            }
        }
    }
}

/// D6.5: the README and the four binding docs (C, WebAssembly, Go, Python) name the same 30 functions.
#[test]
fn d6_5_docs_name_the_same_functions() {
    let want: BTreeSet<String> = SPECS.iter().map(|s| s.f.to_string()).collect();
    assert_eq!(want.len(), 30);
    for path in ["README.md", "docs/c-api.md", "docs/wasm.md", "docs/go.md", "docs/python.md"] {
        let text = repo_text(path);
        let found: BTreeSet<String> = text
            .split('`')
            .skip(1)
            .step_by(2)
            .map(|t| t.strip_prefix("rm_physstats_").unwrap_or(t))
            .map(|t| t.strip_suffix("_f32").unwrap_or(t))
            .filter(|t| want.contains(*t))
            .map(str::to_string)
            .collect();
        assert_eq!(found, want, "{path}: missing {:?}", want.difference(&found).collect::<Vec<_>>());
    }
}
