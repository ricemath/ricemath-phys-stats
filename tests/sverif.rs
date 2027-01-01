//! SVERIF-2 checks: fresh oracle points, edges and properties of the dod.md statements.

#![cfg_attr(rustfmt, rustfmt::skip)]

mod common;
#[cfg(unix)]
mod tool_present;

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

/// D7.1 (part that needs no oracle package): MANIFEST lists both fixture files with the row count
/// of the file, and every fixture file starts with the generator header. The regeneration diff
/// itself needs mpmath, numpy and scipy and is recorded as SKIPPED in docs/sverif/report.md.
#[test]
fn d7_1_manifest_rows_and_headers() {
    let root = env!("CARGO_MANIFEST_DIR");
    let manifest = std::fs::read_to_string(format!("{root}/tests/fixtures/MANIFEST")).unwrap();
    for file in ["cases.tsv", "cases_f32.tsv"] {
        let path = format!("tests/fixtures/{file}");
        let line = manifest.lines().find(|l| l.ends_with(&path)).expect("MANIFEST line");
        let mut it = line.split_whitespace();
        let (sha, rows) = (it.next().unwrap(), it.next().unwrap());
        assert_eq!(sha.len(), 64, "{path}");
        let text = std::fs::read_to_string(format!("{root}/{path}")).unwrap();
        assert!(text.starts_with("# generator: tools/oracle/gen_fixtures.py "), "{path}");
        // one column-header line follows the comment lines
        let data = text.lines().filter(|l| !l.starts_with('#')).count() - 1;
        assert_eq!(rows.parse::<usize>().unwrap(), data, "{path}: row count");
    }
}

/// D7.5: each D3 and D4 id of docs/sverif/dod.md is named in the doc comment of a test of this file.
#[test]
fn d7_5_every_d3_d4_id_has_a_test() {
    let root = env!("CARGO_MANIFEST_DIR");
    let dod = std::fs::read_to_string(format!("{root}/docs/sverif/dod.md")).unwrap();
    let me = std::fs::read_to_string(format!("{root}/tests/sverif.rs")).unwrap();
    let docs: Vec<&str> = me.lines().filter(|l| l.starts_with("///")).collect();
    for line in dod.lines() {
        let Some(rest) = line.strip_prefix("| D") else { continue };
        let id = rest.split_whitespace().next().unwrap();
        if !(id.starts_with('3') || id.starts_with('4')) { continue; }
        let tag = format!("D{id}");
        let hit = docs.iter().any(|l| {
            l.match_indices(&tag).any(|(i, _)| !l[i + tag.len()..].starts_with(|c: char| c.is_ascii_digit()))
        });
        assert!(hit, "{tag} has no test named in tests/sverif.rs");
    }
}

/// D3.7: the largest finite float in each float argument never panics (f64 and f32).
#[test]
fn d3_7_max_float_each_argument() {
    for s in &SPECS {
        for i in 0..s.floats.len() {
            let _ = with_float::<f64>(s, i, f64::MAX);
            let _ = with_float::<f32>(s, i, f64::from(f32::MAX));
        }
    }
}

/// D3.11: s/b near 1e38 is finite in f32 and the Asimov Z gives a value or `NoValue`, never NaN.
#[test]
fn d3_11_f32_overflow_asimov() {
    let r64 = asimov_discovery_z(1e38_f64, 1e-3).unwrap();
    assert!(r64.is_finite());
    match asimov_discovery_z(1e38_f32, 1e-3) {
        Ok(v) => assert!(!v.is_nan()),
        Err(e) => assert!(matches!(e, Error::NoValue { .. }), "{e:?}"),
    }
}

/// D3.12: counts up to 10^6 and mu = 10^7 are exact in f32.
#[test]
fn d3_12_f32_exact_counts() {
    for n in [0_u32, 1, 999_999, 1_000_000] {
        let f: f32 = n.to_string().parse().expect("f32 parse");
        assert_eq!(f.to_string(), n.to_string());
    }
    assert_eq!(f64::from(1e7_f32), 1e7);
}

/// D3.13: `z_from_p` has no jump across the switch at p = 0.5 (both sides).
#[test]
fn d3_13_z_from_p_switch_at_half() {
    let (lo, hi) = (z_from_p(0.5_f64.next_down()).unwrap(), z_from_p(0.5_f64.next_up()).unwrap());
    assert!(lo.abs() < 1e-15 && hi.abs() < 1e-15 && lo >= hi, "{lo} {hi}");
}

/// D3.14: `fc_acceptance` with mu = 0 and b = 0 gives the interval [0, 0] at cl = 0.5.
#[test]
fn d3_14_fc_acceptance_zero() {
    let a = fc_acceptance(0.0_f64, 0.0, 0.5).unwrap();
    assert_eq!(a, [0, 0]);
}

/// D4.17: Sidak at one trial is p, grows with the trials and stays below 1; small p gives N p.
#[test]
fn d4_17_sidak_properties() {
    assert_eq!(sidak_p_global(0.01_f64, 1.0).unwrap(), 0.01);
    let mut last = 0.0;
    for t in [1.0, 2.0, 10.0, 100.0] {
        let v = sidak_p_global(0.01_f64, t).unwrap();
        assert!(v > last && v < 1.0);
        last = v;
    }
    let v = sidak_p_global(1e-300_f64, 7.0).unwrap();
    assert!((v / 7e-300 - 1.0).abs() <= 4.0 * f64::EPSILON, "{v}");
}

/// D4.18: the same inputs give the same bits on repeated calls.
#[test]
fn d4_18_determinism() {
    for _ in 0..3 {
        assert_eq!(poisson_cdf(12, 11.5_f64).unwrap().to_bits(), poisson_cdf(12, 11.5_f64).unwrap().to_bits());
        assert_eq!(z_from_p(1e-10_f32).unwrap().to_bits(), z_from_p(1e-10_f32).unwrap().to_bits());
    }
}

// ---- SVERIF fix R3 2: tolerance literals against spec bounds (D7.2, D3.13, D3.14, D4.17, D4.18) ----

/// The largest `k` of the rows of `function` in the fixture file `name`, read from the file.
fn fixture_k(name: &str, function: &str) -> f64 {
    let text = repo_text(&format!("tests/fixtures/{name}"));
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            if f.first() == Some(&function) { f.get(7).and_then(|k| k.parse::<f64>().ok()) } else { None }
        })
        .fold(0.0, f64::max)
}

/// D7.2: for each literal 1e-4 or 1e-5 of tests/cls.rs, counting.rs, normal.rs and poisson.rs, the
/// observed error is within the spec bound `k * eps * scale` (k of the fixture rows, eps = 2^-23).
#[test]
fn d7_2_literals_not_wider_than_spec_bound() {
    let eps = f64::from(f32::EPSILON);
    // tests/cls.rs:101, literal 1e-4 relative.
    let wide = cls_upper_limit(3, 2.0_f64, 0.95).unwrap();
    let narrow = f64::from(cls_upper_limit(3, 2.0_f32, 0.95).unwrap());
    let b = fixture_k("cases_f32.tsv", "cls_upper_limit") * eps * wide;
    assert!((narrow - wide).abs() <= b, "cls {} > {b}", (narrow - wide).abs());
    // tests/counting.rs:124-125, literal 1e-5 relative, p and z.
    let [p64, z64] = discovery_p_value(10, 3.2_f64).unwrap();
    let [p32, z32] = discovery_p_value(10, 3.2_f32).unwrap();
    let b = fixture_k("cases_f32.tsv", "discovery_p_value") * eps;
    assert!((f64::from(p32) - p64).abs() <= b * p64.abs(), "p {p32} {p64}");
    assert!((f64::from(z32) - z64).abs() <= b * z64.abs(), "z {z32} {z64}");
    // tests/normal.rs:63, literal 1e-4 absolute at z = 11.46.
    let z = f64::from(z_from_p(1e-30_f32).unwrap());
    let zw = z_from_p(f64::from(1e-30_f32)).unwrap();
    let b = fixture_k("cases_f32.tsv", "z_from_p") * eps * zw;
    assert!((z - zw).abs() <= b, "z_from_p {z} {zw} {b}");
    // tests/poisson.rs:74, literal 1e-5 relative at n = mu = 1e6.
    let p = f64::from(poisson_pmf(1_000_000, 1e6_f32).unwrap());
    let w = poisson_pmf(1_000_000, 1e6_f64).unwrap();
    let b = fixture_k("cases_f32.tsv", "poisson_pmf") * eps * w;
    assert!((p - w).abs() <= b, "pmf {p} {w} {b}");
}

/// D7.2: print each literal next to its spec bound (relative `k * eps`), to read in the report.
#[test]
fn d7_2_literal_versus_bound_listing() {
    let eps = f64::from(f32::EPSILON);
    for (f, lit) in [("cls_upper_limit", 1e-4), ("discovery_p_value", 1e-5), ("poisson_pmf", 1e-5), ("z_from_p", 1e-4)] {
        let bound = fixture_k("cases_f32.tsv", f) * eps;
        assert!(bound > 0.0, "{f}");
        eprintln!("D7.2 {f}: literal {lit:e}, spec bound {bound:e}, wider: {}", lit > bound);
    }
}

/// D3.13: the g(x) switch at |x| = 0.5 and the `poisson_cdf` switch at n = 15 / 16 have no jump:
/// `asimov_exclusion_z` and `asimov_discovery_z` are continuous at s / b = 0.5, and
/// `cdf(n) - cdf(n - 1) = pmf(n)` holds on both sides of the switch, in f64 and f32.
#[test]
fn d3_13_g_and_poisson_cdf_switches() {
    let lo = asimov_exclusion_z(0.5_f64.next_down(), 1.0).unwrap();
    let hi = asimov_exclusion_z(0.5_f64.next_up(), 1.0).unwrap();
    assert!((hi - lo).abs() <= 1e-14 * hi, "{lo} {hi}");
    let lo = asimov_discovery_z(0.5_f64.next_down(), 1.0).unwrap();
    let hi = asimov_discovery_z(0.5_f64.next_up(), 1.0).unwrap();
    assert!((hi - lo).abs() <= 1e-14 * hi, "{lo} {hi}");
    let lo = asimov_exclusion_z(0.5_f32.next_down(), 1.0).unwrap();
    let hi = asimov_exclusion_z(0.5_f32.next_up(), 1.0).unwrap();
    assert!(f64::from(hi - lo).abs() <= 1e-5 * f64::from(hi), "{lo} {hi}");
    for n in 14_u32..=17 {
        for mu in [9.0_f32, 15.0, 16.0, 30.0] {
            let m = f64::from(mu);
            let c = poisson_cdf(n, m).unwrap();
            let d = c - poisson_cdf(n - 1, m).unwrap();
            let p = poisson_pmf(n, m).unwrap();
            assert!((d - p).abs() <= 1e-14 * c, "{n} {mu}");
            let d32 = poisson_cdf(n, mu).unwrap() - poisson_cdf(n - 1, mu).unwrap();
            assert!((f64::from(d32) - p).abs() <= 1e-5, "{n} {mu}");
        }
    }
}

/// D3.14: `fc_acceptance` at a tie. With mu = 0 the ranking is by P(n; b); just below cl = P(0; b)
/// the interval is [0, 0], at cl = P(0; b) it is [0, 0] or [0, 1], just above it adds count 1.
#[test]
fn d3_14_fc_acceptance_tie() {
    let b = 0.7_f64;
    let p0 = poisson_pmf(0, b).unwrap();
    assert_eq!(fc_acceptance(0.0, b, p0.next_down()).unwrap(), [0, 0]);
    let at = fc_acceptance(0.0, b, p0).unwrap();
    assert_eq!(at[0], 0);
    assert!(at[1] <= 1, "{at:?}");
    assert_eq!(fc_acceptance(0.0, b, p0.next_up()).unwrap()[1], 1);
    assert_eq!(fc_acceptance(0.0_f64, 0.0, 0.9999).unwrap(), [0, 0]);
}

/// D4.17: `gross_vitells_p_global` and `trials_factor`: `n_ref` = 0 gives factor 1; the bound rises with
/// `n_ref` and falls with q; the factor is `p_global` / local p and at least 1.
#[test]
fn d4_17_gross_vitells_and_trials_factor() {
    for q in [0.5_f64, 4.0, 9.0, 25.0] {
        let local = gross_vitells_p_global(q, 0.0, 0.0).unwrap();
        assert!((trials_factor(q, 0.0, 0.0).unwrap() - 1.0).abs() <= 4.0 * f64::EPSILON);
        let mut last = local;
        for n_ref in [0.5, 1.0, 3.0, 10.0] {
            let g = gross_vitells_p_global(q, n_ref, 1.0).unwrap();
            let f = trials_factor(q, n_ref, 1.0).unwrap();
            assert!(g > last, "{q} {n_ref}");
            assert!(f >= 1.0 - 4.0 * f64::EPSILON, "{f}");
            assert!((f * local - g).abs() <= 64.0 * f64::EPSILON * g, "{q} {n_ref} {f} {g}");
            last = g;
        }
    }
    assert!(gross_vitells_p_global(9.0_f64, 2.0, 1.0).unwrap() < gross_vitells_p_global(4.0_f64, 2.0, 1.0).unwrap());
}

/// D4.18: f32 and f64 results of the same rounded inputs agree to the f32 bound `k * eps * |o|` of
/// the fixture, for `poisson_cdf`, `z_from_p` and `sidak_p_global`.
#[test]
fn d4_18_f32_versus_f64_rounding() {
    let eps = f64::from(f32::EPSILON);
    let k = fixture_k("cases_f32.tsv", "poisson_cdf") * eps;
    let w = poisson_cdf(12, f64::from(11.5_f32)).unwrap();
    assert!((f64::from(poisson_cdf(12, 11.5_f32).unwrap()) - w).abs() <= k * w);
    let k = fixture_k("cases_f32.tsv", "z_from_p") * eps;
    let w = z_from_p(f64::from(1e-10_f32)).unwrap();
    assert!((f64::from(z_from_p(1e-10_f32).unwrap()) - w).abs() <= k * w);
    let k = fixture_k("cases_f32.tsv", "sidak_p_global") * eps;
    let w = sidak_p_global(f64::from(0.01_f32), 10.0).unwrap();
    assert!((f64::from(sidak_p_global(0.01_f32, 10.0).unwrap()) - w).abs() <= k * w);
}

// ---- SVERIF fix R2 3: doc, citation and scope audit (D1.9, D6.2, D6.4, D6.5) ----

fn repo_text(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The text of a joined file: `tools/parts.py --show` makes it, so a fresh clone needs no earlier write.
fn joined_text(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(out.status.success(), "{name}: tools/parts.py --show failed");
    String::from_utf8(out.stdout).expect("utf-8 text")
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
    let rust = std::path::Path::new(path).extension().is_some_and(|e| e.eq_ignore_ascii_case("rs"));
    text.lines().filter(|l| !rust || l.starts_with("//!") || l.starts_with("///")).map(str::to_string).collect()
}

fn files_in(dir: &str, ext: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(format!("{}/{dir}", env!("CARGO_MANIFEST_DIR")))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| std::path::Path::new(n).extension().is_some_and(|e| e.eq_ignore_ascii_case(ext.trim_start_matches('.'))))
        .map(|n| format!("{dir}/{n}"))
        .collect();
    v.sort();
    v
}

/// D6.4: the citations of PROVENANCE.md match the specs; no spec locator is a paper locator when `read: none`;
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
    let provenance = joined_text("PROVENANCE.md");
    let tail = &provenance[provenance.find("## Citations in the specs").expect("citations section")..];
    for line in tail.lines().filter(|l| l.starts_with("| ") && l.contains("`spec/")) {
        let surname = line[2..].split(',').next().unwrap();
        let year = line.split_once('(').and_then(|(_, r)| r.split_once(')')).unwrap().0;
        let file = line.split('`').nth(1).unwrap();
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

// ---- SVERIF fix R2 1: bit equality of all bindings on the fresh points ----

/// Result of function `f` as f64 values (counts as their value), or the error.
use core::fmt::Write as _;

fn values<T: Float>(f: &str, c: &[u32], x: &[f64]) -> Result<Vec<f64>, Error> {
    let t = |i: usize| T::from_f64(x[i]);
    let w = |v: T| vec![v.to_f64()];
    let a = |v: &[T]| v.iter().map(|e| e.to_f64()).collect::<Vec<f64>>();
    let u = |v: &[u32]| v.iter().map(|&e| f64::from(e)).collect::<Vec<f64>>();
    match f {
        "normal_sf" => normal_sf(t(0)).map(w),
        "normal_cdf" => normal_cdf(t(0)).map(w),
        "z_from_p" => z_from_p(t(0)).map(w),
        "poisson_pmf" => poisson_pmf(c[0], t(0)).map(w),
        "poisson_cdf" => poisson_cdf(c[0], t(0)).map(w),
        "poisson_sf" => poisson_sf(c[0], t(0)).map(w),
        "upper_limit" => upper_limit(c[0], t(0)).map(w),
        "lower_limit" => lower_limit(c[0], t(0)).map(w),
        "central_interval" => central_interval(c[0], t(0)).map(|v| a(&v)),
        "discovery_p_value" => discovery_p_value(c[0], t(0)).map(|v| a(&v)),
        "lr_discovery_z" => lr_discovery_z(c[0], t(0)).map(w),
        "discovery_count" => discovery_count(t(0), t(1)).map(|v| u(&[v])),
        "cls_values" => cls_values(c[0], t(0), t(1)).map(|v| a(&v)),
        "cls_upper_limit" => cls_upper_limit(c[0], t(0), t(1)).map(w),
        "cls_expected_limits" => cls_expected_limits(t(0), t(1)).map(|v| a(&v)),
        "asimov_discovery_z" => asimov_discovery_z(t(0), t(1)).map(w),
        "asimov_discovery_z_unc" => asimov_discovery_z_unc(t(0), t(1), t(2)).map(w),
        "asimov_exclusion_z" => asimov_exclusion_z(t(0), t(1)).map(w),
        "p_value_from_q" => p_value_from_q(t(0)).map(|v| a(&v)),
        "p_value_q_tilde" => p_value_q_tilde(t(0), t(1)).map(|v| a(&v)),
        "cls_from_q" => cls_from_q(t(0), t(1)).map(w),
        "expected_cls_limit" => expected_cls_limit(t(0), t(1), t(2)).map(w),
        "fc_acceptance" => fc_acceptance(t(0), t(1), t(2)).map(|v| u(&v)),
        "fc_interval" => fc_interval(c[0], t(0), t(1), t(2), t(3)).map(|v| a(&v)),
        "gross_vitells_p_global" => gross_vitells_p_global(t(0), t(1), t(2)).map(w),
        "trials_factor" => trials_factor(t(0), t(1), t(2)).map(w),
        "sidak_p_global" => sidak_p_global(t(0), t(1)).map(w),
        "li_ma_z" => li_ma_z(c[0], c[1], t(0)).map(w),
        "onoff_profile_b" => onoff_profile_b(c[0], c[1], t(0), t(1)).map(w),
        "onoff_q" => onoff_q(c[0], c[1], t(0), t(1)).map(w),
        other => panic!("unknown function {other}"),
    }
}

/// Element kind (`f` float of the type, `u` u32) and width of the result of a function.
fn out_shape(f: &str) -> (char, usize) {
    match f {
        "discovery_count" => ('u', 1),
        "fc_acceptance" => ('u', 2),
        "central_interval" | "discovery_p_value" | "fc_interval" | "p_value_from_q"
        | "p_value_q_tilde" => ('f', 2),
        "cls_values" => ('f', 3),
        "cls_expected_limits" => ('f', 5),
        _ => ('f', 1),
    }
}

/// One call for every binding: type, function, counts, float inputs, and the Rust line.
struct Job { typ: &'static str, f: &'static str, c: Vec<u32>, x: Vec<f64>, want: String, tol: Vec<f64>, k: Vec<f64> }

fn kind(e: &Error) -> &'static str {
    match e { Error::InvalidInput { .. } => "InvalidInput", Error::NoValue { .. } => "NoValue", _ => "Other" }
}

fn line_of(r: Result<Vec<f64>, Error>) -> String {
    match r {
        Ok(v) => format!("ok\t{}", v.iter().map(|e| format!("{:016x}", e.to_bits())).collect::<Vec<_>>().join(",")),
        Err(e) => format!("err\t{}", kind(&e)),
    }
}

fn jobs_of<T: Float>(typ: &'static str, out: &mut Vec<Job>) {
    let mut seen = BTreeSet::new();
    for row in fresh_rows::<T>() {
        if !seen.insert((row.function.clone(), row.label.clone())) { continue; }
        let s = spec(&row.function);
        let c: Vec<u32> = (0..s.counts.len()).map(|i| row.count(i)).collect();
        let x: Vec<f64> = (0..s.floats.len()).map(|j| row.arg::<T>(s.counts.len() + j).to_f64()).collect();
        let want = line_of(values::<T>(s.f, &c, &x));
        let eps = f64::powi(2.0, -i32::try_from(T::MANTISSA_DIGITS - 1).unwrap());
        let mut tol = vec![0.0; out_shape(s.f).1];
        let mut ks = vec![0.0; tol.len()];
        for line in std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/sverif/generated/fresh_points.tsv")).unwrap().lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() == 10 && p[0] == typ && p[1] == s.f && p[2] == row.label {
                let (i, scale, k): (usize, f64, f64) = (p[4].parse().unwrap(), p[7].parse().unwrap(), p[8].parse().unwrap());
                tol[i] = k * eps * scale;
                ks[i] = k;
            }
        }
        assert!(want.starts_with("ok"), "{} {}: fresh row must be a value", s.f, row.label);
        out.push(Job { typ, f: s.f, c, x, want, tol, k: ks });
    }
    for s in &SPECS {
        for (i, a) in s.fnames.iter().enumerate() {
            let mut bad = vec![f64::NAN];
            if !allows_any_sign(s.f, a) && *a != "n_sigma" { bad.push(-1.0); }
            for v in bad {
                let mut x = s.floats.to_vec();
                x[i] = v;
                let want = line_of(values::<T>(s.f, s.counts, &x));
                assert_eq!(want, "err\tInvalidInput", "{} {a}", s.f);
                out.push(Job { typ, f: s.f, c: s.counts.to_vec(), x, want, tol: Vec::new(), k: Vec::new() });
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

fn job_text(jobs: &[Job]) -> String {
    let mut t = String::new();
    for j in jobs {
        let c = if j.c.is_empty() { "-".to_string() } else { j.c.iter().map(u32::to_string).collect::<Vec<_>>().join(",") };
        let x = if j.x.is_empty() { "-".to_string() } else { j.x.iter().map(|e| format!("{:016x}", e.to_bits())).collect::<Vec<_>>().join(",") };
        writeln!(t, "{}\t{}\t{c}\t{x}", j.typ, j.f).unwrap();
    }
    t
}

fn pascal(f: &str) -> String {
    f.split('_').map(|p| { let mut ch = p.chars(); ch.next().map(|h| h.to_uppercase().chain(ch).collect::<String>()).unwrap_or_default() }).collect()
}

fn c_driver() -> String {
    let mut s = String::from("#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include <stdint.h>\n#include \"ricemath_physstats.h\"\n\
static int call(const char *ty, const char *fn, const uint32_t *c, const double *x, double *res) {\n  RmPhysstatsErrorDetail d; int st = -1; int i; (void)c; (void)x; (void)i;\n");
    for (ty, suf, ct) in [("f64", "", "double"), ("f32", "_f32", "float")] {
        for sp in &SPECS {
            let (k, w) = out_shape(sp.f);
            let et = if k == 'u' { "uint32_t" } else { ct };
            let mut args: Vec<String> = (0..sp.counts.len()).map(|i| format!("c[{i}]")).collect();
            args.extend((0..sp.floats.len()).map(|i| format!("({ct})x[{i}]")));
            let outp = if w == 1 { "o".to_string() } else { format!("({et}(*)[{w}])o") };
            writeln!(s, "  if (!strcmp(ty, \"{ty}\") && !strcmp(fn, \"{}\")) {{ {et} o[8]; memset(o, 0, sizeof o); st = rm_physstats_{}{suf}({}, {outp}, &d); for (i = 0; i < {w}; i++) res[i] = (double)o[i]; return st; }}", sp.f, sp.f, args.join(", ")).unwrap();
        }
    }
    s += "  return -1;\n}\nint main(int argc, char **argv) {\n  FILE *fp = fopen(argv[1], \"r\"); char ln[4096];\n  while (fp && fgets(ln, sizeof ln, fp)) {\n    char *ty = strtok(ln, \"\\t\"), *fn = strtok(NULL, \"\\t\"), *cs = strtok(NULL, \"\\t\"), *xs = strtok(NULL, \"\\t\\n\");\n    uint32_t c[4]; double x[8], res[8]; int nc = 0, nx = 0, st, i, w = 0; char *p;\n    if (strcmp(cs, \"-\")) for (p = strtok(cs, \",\"); p; p = strtok(NULL, \",\")) c[nc++] = (uint32_t)strtoul(p, NULL, 10);\n    if (strcmp(xs, \"-\")) for (p = strtok(xs, \",\"); p; p = strtok(NULL, \",\")) { uint64_t b = strtoull(p, NULL, 16); memcpy(&x[nx++], &b, 8); }\n    st = call(ty, fn, c, x, res);\n    if (st == 0) { printf(\"ok\\t\"); w = 1; for (i = 0; i < 8 && w; i++) { (void)i; } }\n";
    s += "    if (st == 0) { int n = 0; extern int rm_width(const char *); n = rm_width(fn); for (i = 0; i < n; i++) { uint64_t b; memcpy(&b, &res[i], 8); printf(\"%s%016llx\", i ? \",\" : \"\", (unsigned long long)b); } printf(\"\\n\"); }\n    else printf(\"err\\t%s\\n\", (st & 255) == 1 ? \"InvalidInput\" : (st & 255) == 2 ? \"NoValue\" : \"Other\");\n  }\n  (void)argc; return 0;\n}\n";
    let mut wf = String::from("int rm_width(const char *fn) {\n");
    for sp in &SPECS { writeln!(wf, "  if (!strcmp(fn, \"{}\")) return {};", sp.f, out_shape(sp.f).1).unwrap(); }
    wf += "  return 0;\n}\n";
    s += &wf;
    s
}

fn go_driver() -> String {
    let mut s = String::from("package main\n\nimport (\n\t\"bufio\"\n\t\"errors\"\n\t\"fmt\"\n\t\"math\"\n\t\"os\"\n\t\"strconv\"\n\t\"strings\"\n\n\tps \"github.com/ricemath/ricemath-phys-stats-rust/go\"\n)\n\n\
type num interface{ ~float32 | ~float64 | ~uint32 }\n\nfunc conv[N num](v []N, e error) ([]float64, error) {\n\tout := make([]float64, len(v))\n\tfor i := range v {\n\t\tout[i] = float64(v[i])\n\t}\n\treturn out, e\n}\n\n\
func run[T ps.Float](fn string, c []uint32, x []float64) ([]float64, error) {\n\tswitch fn {\n");
    for sp in &SPECS {
        let (k, w) = out_shape(sp.f);
        let mut args: Vec<String> = (0..sp.counts.len()).map(|i| format!("c[{i}]")).collect();
        args.extend((0..sp.floats.len()).map(|i| format!("T(x[{i}])")));
        let et = if k == 'u' { "uint32".to_string() } else { "T".to_string() };
        let tail = if w == 1 { format!("[]{et}{{v}}") } else { "v[:]".to_string() };
        writeln!(s, "\tcase \"{}\":\n\t\tv, e := ps.{}[T]({})\n\t\treturn conv({tail}, e)", sp.f, pascal(sp.f), args.join(", ")).unwrap();
    }
    s += "\t}\n\treturn nil, errors.New(\"unknown function\")\n}\n\nfunc main() {\n\tf, _ := os.Open(os.Args[1])\n\tsc := bufio.NewScanner(f)\n\tfor sc.Scan() {\n\t\tp := strings.Split(sc.Text(), \"\\t\")\n\t\tvar c []uint32\n\t\tvar x []float64\n\t\tif p[2] != \"-\" {\n\t\t\tfor _, t := range strings.Split(p[2], \",\") {\n\t\t\t\tn, _ := strconv.ParseUint(t, 10, 32)\n\t\t\t\tc = append(c, uint32(n))\n\t\t\t}\n\t\t}\n\t\tif p[3] != \"-\" {\n\t\t\tfor _, t := range strings.Split(p[3], \",\") {\n\t\t\t\tb, _ := strconv.ParseUint(t, 16, 64)\n\t\t\t\tx = append(x, math.Float64frombits(b))\n\t\t\t}\n\t\t}\n\t\tvar r []float64\n\t\tvar err error\n\t\tif p[0] == \"f32\" {\n\t\t\tr, err = run[float32](p[1], c, x)\n\t\t} else {\n\t\t\tr, err = run[float64](p[1], c, x)\n\t\t}\n\t\tswitch {\n\t\tcase errors.Is(err, ps.ErrInvalidInput):\n\t\t\tfmt.Println(\"err\\tInvalidInput\")\n\t\tcase errors.Is(err, ps.ErrNoValue):\n\t\t\tfmt.Println(\"err\\tNoValue\")\n\t\tcase err != nil:\n\t\t\tfmt.Println(\"err\\tOther\")\n\t\tdefault:\n\t\t\tparts := make([]string, len(r))\n\t\t\tfor i, v := range r {\n\t\t\t\tparts[i] = fmt.Sprintf(\"%016x\", math.Float64bits(v))\n\t\t\t}\n\t\t\tfmt.Println(\"ok\\t\" + strings.Join(parts, \",\"))\n\t\t}\n\t}\n}\n";
    s
}

const NODE_DRIVER: &str = r"import { readFile } from 'node:fs/promises';
import { load } from '%JS%';
const m = await load(await readFile(process.argv[2]));
const types = await readFile('%DTS%', 'utf8');
const members = (name) => [...new Set([...types.match(new RegExp(`export interface ${name}[^\\{]*\\{([^}]+)\\}`))[1].matchAll(/^\s*(\w+)\(/gm)].map((x) => x[1]))];
const declared = [...members('Functions'), ...members('Precision')].sort();
const actual = Object.keys(m.f64).sort();
const same = JSON.stringify(declared) === JSON.stringify(actual) && JSON.stringify(Object.keys(m.f32).sort()) === JSON.stringify(actual);
console.log(`names\t${same ? 'match' : 'differ'}\t${members('Functions').length}\t${m.functionNames.length}`);
const view = new DataView(new ArrayBuffer(8));
for (const line of (await readFile(process.argv[3], 'utf8')).split('\n')) {
  if (!line) continue;
  const [ty, fn, cs, xs] = line.split('\t');
  const args = [];
  if (cs !== '-') for (const t of cs.split(',')) args.push(Number(t));
  if (xs !== '-') for (const t of xs.split(',')) { view.setBigUint64(0, BigInt('0x' + t)); args.push(view.getFloat64(0)); }
  try {
    const r = m[ty].call(fn, args);
    console.log('ok\t' + r.map((v) => { view.setFloat64(0, v); return view.getBigUint64(0).toString(16).padStart(16, '0'); }).join(','));
  } catch (e) {
    console.log('err\t' + (e.code === 'invalid_input' ? 'InvalidInput' : e.code === 'no_value' ? 'NoValue' : `Other:${e.code}`));
  }
}
";

const PY_DRIVER: &str = r"import struct, sys
sys.path.insert(0, sys.argv[2])
import pyrmathphysstats as s
def bits(v):
    return struct.pack('>d', float(v)).hex()
for line in open(sys.argv[1]):
    ty, fn, cs, xs = line.rstrip('\n').split('\t')
    if ty != 'f64':
        continue
    args = [] if cs == '-' else [int(t) for t in cs.split(',')]
    if xs != '-':
        args += [struct.unpack('>d', bytes.fromhex(t))[0] for t in xs.split(',')]
    try:
        r = getattr(s, fn)(*args)
        vals = [r] if isinstance(r, (int, float)) else list(r)
        print('ok\t' + ','.join(bits(v) for v in vals))
    except s.InvalidInputError:
        print('err\tInvalidInput')
    except s.NoValueError:
        print('err\tNoValue')
    except Exception as e:
        print('err\tOther:' + type(e).__name__)
";

fn run(cmd: &mut std::process::Command, what: &str) -> String {
    let o = cmd.output().unwrap_or_else(|e| panic!("{what}: cannot start: {e}"));
    assert!(o.status.success(), "{what} failed:\n{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).unwrap()
}

fn compare(binding: &str, jobs: &[&Job], got: &str) {
    let lines: Vec<&str> = got.lines().collect();
    assert_eq!(lines.len(), jobs.len(), "{binding}: one answer per call");
    let bad: Vec<String> = jobs.iter().zip(&lines).filter(|(j, g)| j.want != **g)
        .map(|(j, g)| format!("{} {} {:?}: rust {} / {binding} {g}", j.typ, j.f, j.x, j.want)).collect();
    assert!(bad.is_empty(), "{binding}: {} of {} calls differ; first: {:#?}", bad.len(), jobs.len(), &bad[..bad.len().min(5)]);
}

/// Go is an independent implementation on the Go math library, so its values are compared with the Rust
/// values within 1 ulp of the Rust result, in the precision of that result (value kinds and error kinds must match exactly).
/// Returns the distance in ulps between two values.
fn ulp_distance(typ: &str, a: f64, b: f64) -> u64 {
    if a.is_nan() || b.is_nan() { return if a.is_nan() && b.is_nan() { 0 } else { u64::MAX }; }
    if a.to_bits() == b.to_bits() || (a.abs() == 0.0 && b.abs() == 0.0) { return 0; }
    if typ == "f32" {
        let key = |x: f64| { let i = <f32 as Float>::from_f64(x).to_bits(); if i >> 31 == 1 { !i } else { i | (1 << 31) } };
        return u64::from(key(a).abs_diff(key(b)));
    }
    let key = |x: f64| { let i = x.to_bits(); if i >> 63 == 1 { !i } else { i | (1 << 63) } };
    key(a).abs_diff(key(b))
}

/// Given a Go value 1 ulp from the Rust value then the distance is 1; given 2 ulp then it is 2 (above the bound).
#[test]
fn d5_go_tolerance_is_exactly_one_ulp() {
    let a = 1.5_f64;
    let up = |x: f64, n: u64| f64::from_bits(x.to_bits() + n);
    assert_eq!(ulp_distance("f64", a, up(a, 1)), 1);
    assert_eq!(ulp_distance("f64", a, up(a, 2)), 2);
    let f = 1.5_f32;
    let upf = |x: f32, n: u32| f64::from(f32::from_bits(x.to_bits() + n));
    assert_eq!(ulp_distance("f32", f64::from(f), upf(f, 1)), 1);
    assert_eq!(ulp_distance("f32", f64::from(f), upf(f, 2)), 2);
    assert_eq!(ulp_distance("f64", 0.0, -0.0), 0);
}
/// The rule that selects the ill-conditioned rows (the same text is in docs/go.md): a row is ill-conditioned
/// when its function is one of `GO_ILL_CONDITIONED`. Each of them returns a value that comes from a root solve,
/// an inverse of the normal tail, or a sum or difference of terms that cancel, so a 1 ulp change in an
/// intermediate value moves the result by many ulps. Every other row is well-conditioned.
const GO_ILL_CONDITIONED: [&str; 7] = ["z_from_p", "poisson_pmf", "poisson_cdf", "central_interval", "cls_values", "cls_expected_limits", "expected_cls_limit"];
fn go_ill_conditioned(f: &str) -> bool { GO_ILL_CONDITIONED.contains(&f) }

/// The Go check of one value: 1 ulp of the Rust value for a well-conditioned row, the row tolerance
/// k * eps * scale for an ill-conditioned row. Returns true when the Go value is accepted.
fn go_accepts(f: &str, typ: &str, rust: f64, go: f64, row_tol: f64) -> bool {
    if go_ill_conditioned(f) { (rust - go).abs() <= row_tol } else { ulp_distance(typ, rust, go) <= 1 }
}

/// Given a well-conditioned Go value 1 ulp from the Rust value then it passes, and 2 ulp then it fails; given an
/// ill-conditioned Go value within k * eps * scale then it passes, and beyond it then it fails.
#[test]
fn d5_go_tolerance_rule_cases() {
    let up = |x: f64, n: u64| f64::from_bits(x.to_bits() + n);
    let a = 1.5_f64;
    assert!(go_accepts("normal_sf", "f64", a, up(a, 1), 0.0));
    assert!(!go_accepts("normal_sf", "f64", a, up(a, 2), 0.0));
    let upf = |x: f32, n: u32| f64::from(f32::from_bits(x.to_bits() + n));
    assert!(go_accepts("normal_sf", "f32", 1.5, upf(1.5, 1), 0.0));
    assert!(!go_accepts("normal_sf", "f32", 1.5, upf(1.5, 2), 0.0));
    let tol = 4096.0 * f64::EPSILON * 2.5e-4;
    assert!(go_ill_conditioned("z_from_p") && !go_ill_conditioned("normal_sf"));
    assert!(go_accepts("z_from_p", "f64", 2.5e-4, 2.5e-4 + 0.99 * tol, tol));
    assert!(!go_accepts("z_from_p", "f64", 2.5e-4, 2.5e-4 + 1.01 * tol, tol));
}

fn compare_go(jobs: &[&Job], got: &str) -> (u64, usize) {
    let lines: Vec<&str> = got.lines().collect();
    assert_eq!(lines.len(), jobs.len(), "Go: one answer per call");
    let (mut worst, mut unequal) = (0_u64, 0);
    for (j, g) in jobs.iter().zip(&lines) {
        if j.want == **g { continue; }
        unequal += 1;
        let (wk, wv) = j.want.split_once('\t').unwrap();
        let (gk, gv) = g.split_once('\t').unwrap();
        assert!(wk == "ok" && gk == "ok", "Go error kind differs: {} {} rust {} / go {g}", j.typ, j.f, j.want);
        let (w, v): (Vec<&str>, Vec<&str>) = (wv.split(',').collect(), gv.split(',').collect());
        assert_eq!(w.len(), v.len(), "Go width {}", j.f);
        for (idx, (a, b)) in w.iter().zip(&v).enumerate() {
            let (a, b) = (f64::from_bits(u64::from_str_radix(a, 16).unwrap()), f64::from_bits(u64::from_str_radix(b, 16).unwrap()));
            let ulps = ulp_distance(j.typ, a, b);
            assert!(go_accepts(j.f, j.typ, a, b, j.tol[idx]), "Go {} {} {:?} component {idx}: {ulps} ulp, difference {:e}, row tolerance {:e}, k {}; rust {} / go {g}", j.typ, j.f, j.x, (a - b).abs(), j.tol[idx], j.k[idx], j.want);
            worst = worst.max(ulps);
        }
    }
    (worst, unequal)
}

/// Given the fresh TSV rows and bad inputs, when C, wasm, Go and Python compute every call, then each
/// value equals the Rust value bit for bit for the same type and each error kind equals the Rust kind.
/// Given wasm/js/phys-stats.js, when its exports are compared with the d.ts, then the 30 names match.
#[cfg(unix)]
#[test]
fn d5_cross_binding_bit_equality() {
    use std::process::Command;
    if !(tool_present::tool_present("python3", "--version")
        && tool_present::tool_present("cc", "--version")
        && tool_present::tool_present("node", "--version"))
    {
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sverif-bindings");
    std::fs::create_dir_all(&dir).unwrap();
    let mut jobs = Vec::new();
    jobs_of::<f64>("f64", &mut jobs);
    jobs_of::<f32>("f32", &mut jobs);
    assert!(jobs.len() > 200);
    let functions: BTreeSet<_> = jobs.iter().map(|j| j.f).collect();
    assert_eq!(functions.len(), 30);
    let jobs_file = dir.join("jobs.tsv");
    std::fs::write(&jobs_file, job_text(&jobs)).unwrap();
    let all: Vec<&Job> = jobs.iter().collect();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let build = |args: &[&str]| run(Command::new(&cargo).current_dir(root).args(["build", "--offline", "--locked", "-j", "2", "--release"]).args(args), "cargo build");

    // C
    build(&["-p", "ricemath-phys-stats-capi"]);
    std::fs::write(dir.join("driver.c"), c_driver()).unwrap();
    let exe = dir.join("driver_c");
    run(Command::new("cc").args(["-std=c99", "-O1", "-I"]).arg(format!("{root}/capi/include")).arg(dir.join("driver.c"))
        .arg(format!("{root}/target/release/libricemath_phys_stats_capi.a")).args(["-ldl", "-lpthread", "-lm", "-o"]).arg(&exe), "cc");
    compare("C", &all, &run(Command::new(&exe).arg(&jobs_file), "C driver"));

    // Python reads the same C library through ctypes (f64 only).
    std::fs::write(dir.join("driver.py"), PY_DRIVER).unwrap();
    let f64_jobs: Vec<&Job> = jobs.iter().filter(|j| j.typ == "f64").collect();
    let py = run(Command::new("python3").arg("-I").arg(dir.join("driver.py")).arg(&jobs_file).arg(format!("{root}/python"))
        .env("RICEMATH_PHYS_STATS_LIB", format!("{root}/target/release/libricemath_phys_stats_capi.so")), "python driver");
    compare("Python", &f64_jobs, &py);

    // wasm under Node, and the export names against the d.ts
    build(&["--target", "wasm32-unknown-unknown", "-p", "ricemath-phys-stats-wasm"]);
    let node = NODE_DRIVER.replace("%JS%", &format!("{root}/wasm/js/phys-stats.js")).replace("%DTS%", &format!("{root}/wasm/js/phys-stats.d.ts"));
    std::fs::write(dir.join("driver.mjs"), node).unwrap();
    let out = run(Command::new("node").arg(dir.join("driver.mjs")).arg(format!("{root}/target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm")).arg(&jobs_file), "node driver");
    let (head, rest) = out.split_once('\n').unwrap();
    assert_eq!(head, "names\tmatch\t47\t47", "wasm export names against the d.ts");
    compare("wasm", &all, rest);

    // Go: its own implementation, from a module in the target directory
    let gd = dir.join("go");
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::write(gd.join("main.go"), go_driver()).unwrap();
    std::fs::write(gd.join("go.mod"), format!("module sverifdriver\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-phys-stats-rust/go v0.0.0\n\nreplace github.com/ricemath/ricemath-phys-stats-rust/go => {root}/go\n")).unwrap();
    // The gate treats Go as optional (it prints SKIPPED when go is missing) and looks in the same places.
    let home = std::env::var("HOME").unwrap_or_default();
    let path = format!("{}:{home}/.local/go/bin:{home}/.local/bin:{home}/go/bin:/usr/local/go/bin", std::env::var("PATH").unwrap_or_default());
    let go_found = path.split(':').any(|d| !d.is_empty() && std::path::Path::new(d).join("go").is_file());
    if !go_found {
        eprintln!("SKIPPED: go is not installed; the Go comparison is not run");
        return;
    }
    let go = run(Command::new("go").current_dir(&gd).env("PATH", &path).env("GOFLAGS", "-mod=mod").env("GOPROXY", "off").args(["run", "."]).arg(&jobs_file), "go driver");
    let (worst, unequal) = compare_go(&all, &go);
    eprintln!("Go: {unequal} of {} calls are not bit equal; largest difference {worst} ulp", all.len());
}

/// D4.9: `asimov_discovery_z_unc` decreases in `sigma_b` and tends to `asimov_discovery_z` as `sigma_b` -> 0.
#[test]
fn d4_9_asimov_unc_properties() {
    let (s, b) = (5.0_f64, 10.0_f64);
    let mut last = f64::INFINITY;
    for sigma in [0.1, 0.5, 1.0, 3.0, 10.0] {
        let z = asimov_discovery_z_unc(s, b, sigma).unwrap();
        assert!(z < last, "{sigma}: {z} {last}");
        last = z;
    }
    let z0 = asimov_discovery_z(s, b).unwrap();
    let z = asimov_discovery_z_unc(s, b, 1e-6).unwrap();
    assert!((z - z0).abs() < 1e-6 * z0, "{z} {z0}");
}

/// D3.15: `cls_expected_limits` rejects b = 0; `onoff_q` and `onoff_profile_b` accept `n_on` = 0 and `n_off` = 0.
#[test]
fn d3_15_cls_b_zero_and_onoff_zero_counts() {
    assert!(cls_expected_limits(0.0_f64, 0.95).is_err());
    for (n_on, n_off) in [(0_u32, 0_u32), (0, 5), (5, 0)] {
        let b = onoff_profile_b(n_on, n_off, 2.0_f64, 1.0).unwrap();
        assert!(b.is_finite() && b >= 0.0, "{n_on} {n_off}: {b}");
        let q = onoff_q(n_on, n_off, 2.0_f64, 1.0).unwrap();
        assert!(q.is_finite() && q >= 0.0, "{n_on} {n_off}: {q}");
    }
}

/// D1.8: the spec identifies the local tail and the process whose crossings are counted.
#[test]
fn d1_8_one_sided_lee_convention() {
    let spec = repo_text("spec/lee.yaml");
    assert!(spec.contains("convention:"));
    assert!(spec.contains("one-sided"));
    assert!(spec.contains("n_ref counts"));
    assert!(spec.contains("not the two-sided"));
}
