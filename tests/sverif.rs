//! SVERIF-2 checks: fresh oracle points, edges and properties of the dod.md statements.
//! The reference values come from `tools/sverif/fresh_points.py`; no value is typed here.

mod common;

use ricemath_phys_stats::*;
use std::collections::BTreeSet;

fn fresh_rows() -> Option<Vec<Vec<String>>> {
    let p: std::path::PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "sverif",
        "generated",
        "fresh_points.tsv",
    ]
    .iter()
    .collect();
    let t = std::fs::read_to_string(p).ok()?;
    Some(
        t.lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
            .map(|l| l.split('\t').map(str::to_string).collect())
            .collect(),
    )
}

fn rel_close(y: f64, o: f64, k: f64) -> bool {
    (y - o).abs() <= k * f64::EPSILON * o.abs().max(f64::MIN_POSITIVE)
}

/// Replays the fresh points in f64 with a loose bound (route O, 64 eps of |o|). The file is made
/// by the generator; when it is absent (SKIPPED in the report) the test checks nothing.
#[test]
fn fresh_points_f64() {
    let Some(rows) = fresh_rows() else { return };
    for r in rows {
        let a: Vec<&str> = r[1].split(',').collect();
        let f = |i: usize| a[i].parse::<f64>().unwrap();
        let n = |i: usize| a[i].parse::<u32>().unwrap();
        let o: Vec<f64> = r[2].split(',').filter_map(|v| v.parse().ok()).collect();
        let got: Vec<f64> = match r[0].as_str() {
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
            "sidak_p_global" => vec![sidak_p_global(f(0), f(1)).unwrap()],
            other => panic!("unknown function {other}"),
        };
        assert_eq!(got.len(), o.len(), "{} {}", r[0], r[1]);
        for (g, e) in got.iter().zip(&o) {
            assert!(
                rel_close(*g, *e, 64.0),
                "{} {}: got {g:e}, oracle {e:e}",
                r[0],
                r[1]
            );
        }
    }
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
    assert!(matches!(
        upper_limit(3, nan),
        Err(Error::InvalidInput { name: "cl", .. })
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

/// D3.7: the largest float is never a panic or a NaN.
#[test]
fn d3_7_max_floats() {
    for r in [
        normal_sf(f64::MAX),
        asimov_discovery_z(f64::MAX, 1.0),
        asimov_discovery_z(1.0, f64::MAX),
    ] {
        if let Ok(v) = r {
            assert!(!v.is_nan());
        }
    }
    for r in [
        asimov_discovery_z(f32::MAX, 1.0),
        upper_limit(3, f32::MAX).map(|v| v),
    ] {
        if let Ok(v) = r {
            assert!(!v.is_nan());
        }
    }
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

/// D4.11 and D4.12: CLs and the expected limits.
#[test]
fn d4_cls() {
    let [cls_sb, cls_b, cls] = cls_values(3, 2.0_f64, 1.5).unwrap();
    assert!(cls >= cls_sb && cls <= 1.0 && cls_b > 0.0 && cls_b <= 1.0);
    let l = cls_expected_limits(3.0_f64, 0.95).unwrap();
    assert!(l.windows(2).all(|w| w[0] <= w[1]));
}

/// D4.15 and D4.17: Li-Ma sign, Sidak identities, trials factor.
#[test]
fn d4_onoff_lee() {
    assert!(li_ma_z(10, 20, 0.5_f64).unwrap().abs() < 1e-12);
    assert!(li_ma_z(15, 20, 0.5_f64).unwrap() > 0.0);
    assert!(li_ma_z(5, 20, 0.5_f64).unwrap() < 0.0);
    assert_eq!(sidak_p_global(0.01_f64, 1.0).unwrap(), 0.01);
    let p = sidak_p_global(1e-300_f64, 100.0).unwrap();
    assert!(rel_close(p, 1e-298, 8.0));
    assert!(trials_factor(9.0_f64, 2.0, 1.0).unwrap() >= 1.0);
}

/// D4.18: the same inputs give the same bits.
#[test]
fn d4_18_determinism() {
    let a = poisson_cdf(123, 117.25_f64).unwrap().to_bits();
    assert_eq!(a, poisson_cdf(123, 117.25_f64).unwrap().to_bits());
}

/// D1.10: the shared replay helper runs a fixture function in both types.
#[test]
fn d1_10_replay_both_types() {
    let r = common::replay::<f64, _>("normal_sf", |c| Ok(vec![normal_sf(c.arg(0))?])).unwrap();
    assert!(r.rows > 0 && r.worst >= 0.0 && r.error_rows <= r.rows && r.x_rows <= r.rows);
    assert!(common::replay::<f32, _>("normal_sf", |c| Ok(vec![normal_sf(c.arg(0))?])).is_ok());
    let wrong =
        common::replay::<f64, _>("normal_sf", |c| Ok(vec![normal_sf(c.arg::<f64>(0))? * 2.0]));
    assert!(wrong.is_err());
    assert_eq!(common::counts::<f64>(&[3]), vec![3.0]);
}
