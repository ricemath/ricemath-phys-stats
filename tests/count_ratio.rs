//! Tests of `count_ratio_interval` and `hardness_ratio_interval`.
//!
//! Route O: the rows of `tests/data/count_ratio.tsv` (mpmath at 60 digits, made by
//! `tools/oracle/gen_count_ratio.py`). Route X and P: the properties below.

use ricemath_phys_stats::{
    Error, RatioMethod, count_ratio_interval, fraction_interval_exact, hardness_ratio_interval,
};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 + 1e-9 * b.abs()
}

fn method(name: &str, rest: &[&str]) -> RatioMethod<f64> {
    match name {
        "exact" => RatioMethod::Exact,
        "wilson" => RatioMethod::Wilson,
        _ => RatioMethod::Bayes {
            prior_a: rest[0].parse().unwrap(),
            prior_b: rest[1].parse().unwrap(),
        },
    }
}

#[test]
fn replay_oracle_rows() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/count_ratio.tsv"
    ))
    .unwrap();
    let mut seen = 0;
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = l.split('\t').collect();
        let a: Vec<&str> = f[1].split('|').collect();
        let v: Vec<&str> = f[2].split(' ').collect();
        let (na, nb): (u32, u32) = (a[0].parse().unwrap(), a[1].parse().unwrap());
        let (ea, eb, cl): (f64, f64, f64) = (
            a[2].parse().unwrap(),
            a[3].parse().unwrap(),
            a[4].parse().unwrap(),
        );
        let m = method(a[5], &a[6..]);
        if f[0] == "ratio" {
            let (lo, hi) = count_ratio_interval(na, nb, ea, eb, cl, m).unwrap();
            assert!(close(lo, v[0].parse().unwrap()), "{l} lo {lo}");
            match (hi, v[1]) {
                (None, "none") => {}
                (Some(h), s) => assert!(close(h, s.parse().unwrap()), "{l} hi {h}"),
                (None, _) => panic!("{l}: upper limit absent"),
            }
        } else {
            let [lo, hi] = hardness_ratio_interval(na, nb, ea, eb, cl, m).unwrap();
            assert!(close(lo, v[0].parse().unwrap()), "{l} lo {lo}");
            assert!(close(hi, v[1].parse().unwrap()), "{l} hi {hi}");
        }
        seen += 1;
    }
    assert!(seen >= 40);
}

#[test]
fn five_and_zero_has_no_upper_limit() {
    for m in [RatioMethod::Exact, RatioMethod::Wilson] {
        let (lo, hi) = count_ratio_interval(5, 0, 1.0_f64, 1.0, 0.9, m).unwrap();
        assert!(lo > 0.0 && lo.is_finite());
        assert!(hi.is_none());
    }
    let (lo, hi) = count_ratio_interval(0, 5, 1.0_f64, 1.0, 0.9, RatioMethod::Exact).unwrap();
    assert_eq!(lo.to_bits(), 0.0_f64.to_bits());
    assert!(hi.is_some());
}

#[test]
fn both_zero_and_bad_inputs_are_errors() {
    let m = RatioMethod::Exact;
    assert!(matches!(
        count_ratio_interval(0, 0, 1.0_f64, 1.0, 0.9, m),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(count_ratio_interval(1, 1, 0.0_f64, 1.0, 0.9, m).is_err());
    assert!(count_ratio_interval(1, 1, 1.0_f64, f64::NAN, 0.9, m).is_err());
    assert!(count_ratio_interval(1, 1, 1.0_f64, 1.0, 1.0, m).is_err());
    assert!(hardness_ratio_interval(0, 0, 1.0_f64, 1.0, 0.9, m).is_err());
    let bad = RatioMethod::Bayes {
        prior_a: 0.0,
        prior_b: 1.0,
    };
    assert!(count_ratio_interval(1, 1, 1.0_f64, 1.0, 0.9, bad).is_err());
}

#[test]
fn hardness_is_the_map_of_the_ratio_and_inside_one() {
    for (a, b) in [(5_u32, 2_u32), (5, 0), (0, 4), (1, 1), (40, 60)] {
        for m in [RatioMethod::Exact, RatioMethod::Wilson] {
            let (rl, rh) = count_ratio_interval(a, b, 2.0_f64, 2.0, 0.9, m).unwrap();
            let [hl, hh] = hardness_ratio_interval(a, b, 2.0_f64, 2.0, 0.9, m).unwrap();
            assert!((hl - (rl - 1.0) / (rl + 1.0)).abs() < 1e-12);
            let want = rh.map_or(1.0, |r| (r - 1.0) / (r + 1.0));
            assert!((hh - want).abs() < 1e-12);
            assert!(-1.0 <= hl && hl <= hh && hh <= 1.0);
            // Equal exposure: 2 p - 1 of the fraction limits.
            let [pl, ph] = fraction_interval_exact(a, a + b, 0.9_f64).unwrap();
            if matches!(m, RatioMethod::Exact) {
                assert!((hl - (2.0 * pl - 1.0)).abs() < 1e-9);
                assert!((hh - (2.0 * ph - 1.0)).abs() < 1e-9);
            }
        }
    }
}

#[test]
fn unequal_exposure_scales_the_ratio() {
    let (l1, h1) = count_ratio_interval(7, 3, 1.0_f64, 1.0, 0.9, RatioMethod::Exact).unwrap();
    let (l2, h2) = count_ratio_interval(7, 3, 2.0_f64, 1.0, 0.9, RatioMethod::Exact).unwrap();
    assert!((l2 - l1 / 2.0).abs() < 1e-12);
    assert!((h2.unwrap() - h1.unwrap() / 2.0).abs() < 1e-12);
}

/// Coverage of the Exact method by the sum over all counts: not below `cl`.
#[test]
fn exact_coverage_is_not_below_the_level() {
    let cl = 0.9_f64;
    for (ea, eb) in [(1.0_f64, 1.0_f64), (2.0, 1.0)] {
        for (ra, rb) in [
            (0.3_f64, 0.3_f64),
            (0.5, 1.0),
            (1.0, 0.4),
            (0.2, 1.5),
            (2.0, 2.0),
        ] {
            let (ma, mb) = (ra * ea, rb * eb);
            let true_r = ra / rb;
            let mut cover = 0.0;
            let mut pa = (-ma).exp();
            for a in 0..60_u32 {
                let mut pb = (-mb).exp();
                for b in 0..60_u32 {
                    if a + b > 0 {
                        let (lo, hi) =
                            count_ratio_interval(a, b, ea, eb, cl, RatioMethod::Exact).unwrap();
                        if lo <= true_r && hi.is_none_or(|h| true_r <= h) {
                            cover += pa * pb;
                        }
                    }
                    pb *= mb / f64::from(b + 1);
                }
                pa *= ma / f64::from(a + 1);
            }
            // The sum drops only the counts (0, 0) and the tail above 59.
            let missing = (-(ma + mb)).exp();
            assert!(cover + missing + 1e-9 >= cl, "{ea} {eb} {ra} {rb}: {cover}");
        }
    }
}
