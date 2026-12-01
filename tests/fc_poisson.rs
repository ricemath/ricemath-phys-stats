//! Tests of the Feldman-Cousins intervals: the replay of every fixture row with the routes
//! O and X, and properties of the acceptance and of the grid interval (route P).

mod common;

use ricemath_phys_stats::fc_poisson::{fc_acceptance, fc_interval};
use ricemath_phys_stats::poisson::poisson_pmf;
use ricemath_phys_stats::Error;

fn replay_counts<T>() -> [(usize, usize); 2]
where
    T: ricemath_phys_stats::Float,
{
    let rows = |report: common::Report| (report.rows, report.error_rows);
    [
        rows(
            common::replay::<T, _>("fc_acceptance", |c| {
                Ok(common::counts(&fc_acceptance(
                    c.arg(0),
                    c.arg(1),
                    c.arg(2),
                )?))
            })
            .unwrap(),
        ),
        rows(
            common::replay::<T, _>("fc_interval", |c| {
                Ok(fc_interval(c.count(0), c.arg(1), c.arg(2), c.arg(3), c.arg(4))?.to_vec())
            })
            .unwrap(),
        ),
    ]
}

#[test]
fn replay_f64_and_f32() {
    assert_eq!(replay_counts::<f64>(), [(23, 3), (20, 4)]);
    assert_eq!(replay_counts::<f32>(), [(23, 3), (20, 4)]);
}

fn probability(low: u32, high: u32, mean: f64) -> f64 {
    let mut sum = 0.0_f64;
    let mut k = low;
    loop {
        sum += poisson_pmf(k, mean).unwrap();
        if k == high {
            break;
        }
        k += 1;
    }
    sum
}

/// `R(k) = P(k; mean) / P(k; max(k, b))`, the same ratio as the acceptance.
fn rank(k: u32, mean: f64, b: f64) -> f64 {
    let best = f64::from(k).max(b);
    poisson_pmf(k, mean).unwrap() / poisson_pmf(k, best).unwrap()
}

fn without_lower_end(low: u32, high: u32, mean: f64, b: f64) -> f64 {
    if low == high {
        return 0.0;
    }
    let drop_high = rank(low, mean, b) >= rank(high, mean, b);
    if drop_high {
        probability(low, high - 1, mean)
    } else {
        probability(low + 1, high, mean)
    }
}

/// Largest integer `k` with `k <= value` (the values here are small means).
fn floor_count(value: f64) -> u32 {
    let mut k = 0_u32;
    while f64::from(k) + 1.0 <= value {
        k += 1;
    }
    k
}

/// Route P: the acceptance holds at least `cl`, and dropping the end of lower rank does not.
#[test]
fn acceptance_holds_the_level_and_the_mode() {
    for mu in [0.5_f64, 2.0, 7.5] {
        for b in [0.0_f64, 3.0] {
            let [low, high] = fc_acceptance(mu, b, 0.9).unwrap();
            let mean = mu + b;
            let covered = probability(low, high, mean);
            assert!(covered >= 0.9, "{mu} {b} [{low}, {high}] {covered}");
            let shorter = without_lower_end(low, high, mean, b);
            assert!(shorter < 0.9, "{mu} {b} [{low}, {high}] {shorter}");
            let mode = floor_count(mean);
            let holds_mode = low <= mode && mode <= high;
            let above = mode + 1;
            let holds_above = low <= above && above <= high;
            assert!(holds_mode || holds_above, "{mu} {b} [{low}, {high}] {mode}");
        }
    }
}

/// Route P: the interval of `n = 0` starts at 0 and its upper end falls as `b` rises.
#[test]
fn interval_of_zero_falls_with_background() {
    let mut previous = f64::MAX;
    for b in [0.0_f64, 1.0, 3.0] {
        let [low, up] = fc_interval(0, b, 0.9, 0.01, 10.005).unwrap();
        if b == 0.0 || b == 3.0 {
            assert_eq!(low.to_bits(), 0, "{b}");
        }
        assert!(up < previous, "{b} {up}");
        previous = up;
    }
}

/// Route P: the upper end rises with `n`, and a `mu_max` below that end has no value.
#[test]
fn interval_upper_end_rises_with_n() {
    let mut previous = 0.0_f64;
    for n in [2_u32, 4, 6] {
        let [low, up] = fc_interval(n, 3.0, 0.9, 0.01, 20.005).unwrap();
        assert!(up > previous, "{n} {up}");
        previous = up;
        assert!(low < up, "{n}");
        assert!(matches!(
            fc_interval(n, 3.0, 0.9, 0.01, low),
            Err(Error::NoValue { .. })
        ));
    }
}
