//! SVERIF-2 checks: fresh oracle points, edges and properties of the dod.md statements.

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
    assert!(matches!(
        poisson_cdf(MAX_COUNT + 1, 5.0_f64),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(poisson_cdf(3, f64::from(MAX_MEAN)).is_ok());
    assert!(poisson_cdf(3, f64::from(MAX_MEAN) + 1.0).is_err());
}

/// D3.3 and D3.8: NaN names its argument; the first bad argument is named.
#[test]
fn d3_nan_names_argument() {
    let nan = f64::NAN;
    assert!(matches!(
        normal_sf(nan),
        Err(Error::InvalidInput { name: "z", .. })
    ));
    assert!(matches!(
        asimov_discovery_z(nan, 1.0),
        Err(Error::InvalidInput { name: "s", .. })
    ));
    assert!(matches!(
        asimov_discovery_z(1.0, nan),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        asimov_discovery_z(nan, nan),
        Err(Error::InvalidInput { name: "s", .. })
    ));
}

/// D3.2, D3.4, D3.5: open and closed ends; infinities and negatives.
#[test]
fn d3_range_ends() {
    assert!(upper_limit(3, 0.0_f64).is_err() && upper_limit(3, 1.0_f64).is_err());
    assert!(asimov_discovery_z(0.0_f64, 1.0).is_ok());
    assert!(asimov_discovery_z(1.0_f64, 0.0).is_err());
    assert!(asimov_discovery_z(-1.0_f64, 1.0).is_err());
    assert_eq!(normal_sf(f64::INFINITY).unwrap(), 0.0);
    assert_eq!(normal_cdf(f64::INFINITY).unwrap(), 1.0);
    assert_eq!(normal_sf(f64::NEG_INFINITY).unwrap(), 1.0);
    assert!(z_from_p(0.0_f64).is_err() && z_from_p(1.0_f64).is_err());
    assert!(z_from_p(f64::MIN_POSITIVE).is_ok());
    assert!(z_from_p(f64::MIN_POSITIVE / 2.0).is_err());
    assert!(cls_expected_limits(0.0_f64, 0.95).is_err());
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
        assert!(rel_close(
            normal_sf(-z).unwrap(),
            normal_cdf(z).unwrap(),
            8.0
        ));
        let back = z_from_p(sf).unwrap();
        assert!(
            (back - z).abs() <= 1e-9 * z.abs().max(1.0),
            "z {z} back {back}"
        );
        z += 0.0371;
    }
}

/// D4.3 and D4.4: closure of the Poisson sums.
#[test]
fn d4_poisson_closure() {
    for (n, mu) in [(0_u32, 0.4_f64), (5, 4.4), (40, 33.3), (200, 190.5)] {
        let s: f64 = (0..=n).map(|k| poisson_pmf(k, mu).unwrap()).sum();
        let c = poisson_cdf(n, mu).unwrap();
        assert!(
            (s - c).abs() <= 1e-13 * c.max(1e-300),
            "n {n} mu {mu}: {s} vs {c}"
        );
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
        assert!(rel_close(
            upper_limit(0, cl).unwrap(),
            -(1.0 - cl).ln(),
            16.0
        ));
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
