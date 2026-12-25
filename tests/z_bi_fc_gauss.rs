//! Tests of `onoff_p_bi`, `onoff_z_bi`, `fc_gauss_acceptance`, `fc_gauss_interval` and
//! `fc_gauss_interval_sigma`.
//!
//! Route O: the rows of `tests/data/z_bi_fc_gauss.tsv` (mpmath, made by
//! `tools/oracle/gen_z_bi_fc_gauss.py`; exact fractions for `n_on + n_off <= 60`). Route P: the
//! properties below (limits, symmetry, continuity, coverage by `normal_cdf`).

use ricemath_phys_stats::{
    Error, fc_gauss_acceptance, fc_gauss_interval, fc_gauss_interval_sigma, li_ma_z, normal_cdf,
    onoff_p_bi, onoff_z_bi,
};

struct Row {
    kind: String,
    args: Vec<f64>,
    vals: Vec<f64>,
}

fn rows(kind: &str) -> Vec<Row> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/z_bi_fc_gauss.tsv"
    ))
    .unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter(|l| l.split('\t').next() == Some(kind))
        .map(|l| {
            let mut parts = l.split('\t');
            let kind = parts.next().unwrap().to_string();
            let args = parts
                .next()
                .unwrap()
                .split('|')
                .map(|v| v.parse().unwrap())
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

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(f64::MIN_POSITIVE)
}

fn count(v: f64) -> u32 {
    v.to_string().parse().unwrap()
}

#[test]
fn p_bi_and_z_bi_match_the_oracle() {
    let table = rows("zbi");
    assert!(table.len() >= 20);
    for r in &table {
        let (n_on, n_off, tau) = (count(r.args[0]), count(r.args[1]), r.args[2]);
        let p = onoff_p_bi(n_on, n_off, tau).unwrap();
        assert!(
            rel(p, r.vals[0]) < 1e-11,
            "{} {n_on} {n_off} {tau}: p {p} vs {}",
            r.kind,
            r.vals[0]
        );
        if n_on == 0 {
            assert!(matches!(
                onoff_z_bi(n_on, n_off, tau),
                Err(Error::NoValue { .. })
            ));
            continue;
        }
        let z = onoff_z_bi(n_on, n_off, tau).unwrap();
        let tol = 1e-11 * r.vals[1].abs().max(1.0);
        assert!(
            (z - r.vals[1]).abs() < tol,
            "{n_on} {n_off} {tau}: z {z} vs {}",
            r.vals[1]
        );
    }
}

#[test]
fn z_bi_of_a_tiny_p_value_is_correct() {
    // p = 2^-1000 (about 9.3e-302): Z from the smaller tail.
    let p = onoff_p_bi(1000, 0, 1.0_f64).unwrap();
    assert!(p > 0.0 && p < 1e-300);
    let z = onoff_z_bi(1000, 0, 1.0_f64).unwrap();
    assert!((z - 37.0).abs() < 1.0);
    assert!(normal_cdf(-z).unwrap() > 0.0);
    assert!(rel(normal_cdf(-z).unwrap(), p) < 1e-9);
}

#[test]
fn z_bi_properties() {
    // n_on = 0: p is 1, Z is not finite.
    assert_eq!(onoff_p_bi(0, 7, 2.0_f64), Ok(1.0));
    assert!(matches!(
        onoff_z_bi(0, 7, 2.0_f64),
        Err(Error::NoValue { .. })
    ));
    // p = 1/2 gives Z = 0; a deficit gives a negative Z.
    assert!(onoff_z_bi(1, 0, 1.0_f64).unwrap().abs() < 1e-14);
    assert!(onoff_z_bi(1, 100, 1.0_f64).unwrap() < 0.0);
    // Large counts agree with Li-Ma to a few per cent.
    let zb = onoff_z_bi(10_000, 100_000, 10.0_f64).unwrap();
    let zl = li_ma_z(10_000, 100_000, 0.1_f64).unwrap();
    assert!((zb - zl).abs() < 0.05 * zl.abs().max(1.0));
    // f32 follows f64.
    let z32 = onoff_z_bi(10, 3, 0.5_f32).unwrap();
    let z64 = onoff_z_bi(10, 3, 0.5_f64).unwrap();
    assert!((f64::from(z32) - z64).abs() < 1e-4);
}

#[test]
fn z_bi_rejects_invalid_input() {
    for tau in [0.0_f64, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            onoff_p_bi(3, 3, tau),
            Err(Error::InvalidInput { name: "tau", .. })
        ));
        assert!(matches!(
            onoff_z_bi(3, 3, tau),
            Err(Error::InvalidInput { name: "tau", .. })
        ));
    }
    assert!(matches!(
        onoff_p_bi(1_000_001, 3, 1.0_f64),
        Err(Error::InvalidInput { name: "n_on", .. })
    ));
    assert!(matches!(
        onoff_z_bi(3, 1_000_001, 1.0_f64),
        Err(Error::InvalidInput { name: "n_off", .. })
    ));
}

#[test]
fn fc_gauss_acceptance_matches_the_oracle() {
    for r in &rows("fcacc") {
        let got = fc_gauss_acceptance(r.args[0], r.args[1]).unwrap();
        for (g, w) in got.iter().zip(&r.vals) {
            assert!(
                (g - w).abs() < 1e-10 * w.abs().max(1.0),
                "{:?}: {got:?} vs {:?}",
                r.args,
                r.vals
            );
        }
    }
}

#[test]
fn fc_gauss_interval_matches_the_oracle() {
    let table = rows("fcint");
    assert!(table.len() >= 50);
    for r in &table {
        let got = fc_gauss_interval(r.args[0], r.args[1]).unwrap();
        for (g, w) in got.iter().zip(&r.vals) {
            assert!(
                (g - w).abs() < 1e-9 * w.abs().max(1.0),
                "{:?}: {got:?} vs {:?}",
                r.args,
                r.vals
            );
        }
    }
}

#[test]
fn coverage_is_cl_on_a_grid() {
    for cl in [0.68_f64, 0.9, 0.95, 0.99] {
        for k in 1..=60_u32 {
            let m = f64::from(k) * 0.1;
            let [x1, x2] = fc_gauss_acceptance(m, cl).unwrap();
            let c = normal_cdf(x2 - m).unwrap() - normal_cdf(x1 - m).unwrap();
            assert!((c - cl).abs() < 1e-12, "m {m} cl {cl}: coverage {c}");
        }
    }
    for r in &rows("fccov") {
        assert!((r.vals[0] - r.args[1]).abs() < 1e-30);
    }
}

#[test]
fn far_above_zero_the_interval_is_the_normal_one() {
    let [lo, hi] = fc_gauss_interval(8.0_f64, 0.9).unwrap();
    let d = 1.644_853_626_951_472_7;
    assert!((lo - (8.0 - d)).abs() < 1e-12 && (hi - (8.0 + d)).abs() < 1e-12);
}

#[test]
fn lower_end_leaves_zero_without_a_jump_in_the_upper_end() {
    // x2(0) is the one-sided quantile of 0.9 (1.2816); the lower end leaves 0 there.
    let edge = 1.281_551_565_544_600_5_f64;
    let below = fc_gauss_interval(edge - 1e-6, 0.9_f64).unwrap();
    let above = fc_gauss_interval(edge + 1e-6, 0.9_f64).unwrap();
    assert!(below[0].abs() < 1e-12);
    assert!(above[0] > 0.0 && above[0] < 1e-4);
    assert!((above[1] - below[1]).abs() < 1e-5);
    // The interval ends rise with x.
    let mut prev = fc_gauss_interval(-2.0_f64, 0.9).unwrap();
    for k in 1..=80_u32 {
        let cur = fc_gauss_interval(-2.0 + f64::from(k) * 0.1, 0.9_f64).unwrap();
        assert!(cur[0] >= prev[0] && cur[1] > prev[1]);
        prev = cur;
    }
}

#[test]
fn sigma_scales_value_and_result() {
    let a = fc_gauss_interval_sigma(3.0_f64, 1.5, 0.9).unwrap();
    let b = fc_gauss_interval(2.0_f64, 0.9).unwrap();
    assert!((a[0] - 1.5 * b[0]).abs() < 1e-12 && (a[1] - 1.5 * b[1]).abs() < 1e-12);
    let c = fc_gauss_interval(2.0_f32, 0.9).unwrap();
    assert!((f64::from(c[1]) - b[1]).abs() < 1e-4);
}

#[test]
fn fc_gauss_rejects_invalid_input() {
    for cl in [0.0_f64, 1.0, -0.1, 1.5, f64::NAN] {
        assert!(matches!(
            fc_gauss_interval(1.0, cl),
            Err(Error::InvalidInput { name: "cl", .. })
        ));
        assert!(matches!(
            fc_gauss_acceptance(1.0, cl),
            Err(Error::InvalidInput { name: "cl", .. })
        ));
        assert!(matches!(
            fc_gauss_interval_sigma(1.0, 1.0, cl),
            Err(Error::InvalidInput { name: "cl", .. })
        ));
    }
    assert!(matches!(
        fc_gauss_interval(f64::NAN, 0.9),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        fc_gauss_interval(f64::INFINITY, 0.9),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        fc_gauss_acceptance(-0.5, 0.9),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        fc_gauss_acceptance(f64::NAN, 0.9),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    for s in [0.0_f64, -1.0, f64::NAN] {
        assert!(matches!(
            fc_gauss_interval_sigma(1.0, s, 0.9),
            Err(Error::InvalidInput { name: "sigma", .. })
        ));
    }
}
