//! Replay routes O and X and route P properties for the Poisson CLs method.

mod common;
#[path = "support/sverif_bounds.rs"]
mod sverif_bounds;

use ricemath_phys_stats::cls::{cls_expected_limits, cls_upper_limit, cls_values};
use ricemath_phys_stats::{Error, Float, MAX_COUNT};

fn replay_counts<T: Float>() -> [(usize, usize); 3] {
    let values = common::replay::<T, _>("cls_values", |c| {
        Ok(cls_values(c.count(0), c.arg(1), c.arg(2))?.to_vec())
    })
    .unwrap();
    let upper = common::replay::<T, _>("cls_upper_limit", |c| {
        Ok(vec![cls_upper_limit(c.count(0), c.arg(1), c.arg(2))?])
    })
    .unwrap();
    let expected = common::replay::<T, _>("cls_expected_limits", |c| {
        Ok(cls_expected_limits(c.arg(0), c.arg(1))?.to_vec())
    })
    .unwrap();
    [
        (values.rows, values.error_rows),
        (upper.rows, upper.error_rows),
        (expected.rows, expected.error_rows),
    ]
}

#[test]
fn replay_f64_and_f32() {
    assert_eq!(replay_counts::<f64>(), [(30, 3), (12, 2), (32, 2)]);
    assert_eq!(replay_counts::<f32>(), [(30, 3), (12, 2), (32, 2)]);
}

fn signal_properties<T: Float>() {
    for n in [0, 3, 10] {
        for b in [T::ZERO, T::ONE, T::from(10)] {
            let [_, _, mut last] = cls_values(n, T::ZERO, b).unwrap();
            assert_eq!(last.to_f64().to_bits(), 1.0_f64.to_bits());
            for s in [T::TWO, T::from(5), T::from(10), T::from(20)] {
                let [_, _, value] = cls_values(n, s, b).unwrap();
                assert!(value < last);
                last = value;
            }
        }
    }
}

#[test]
fn zero_signal_and_monotonicity() {
    signal_properties::<f64>();
    signal_properties::<f32>();
}

fn zero_count<T: Float>() {
    for level in [0.5, 0.9, 0.95, 0.99] {
        let cl = T::from_f64(level);
        let exact = -(T::ONE - cl).ln();
        for background in [0, 1, 3, 10] {
            let up = cls_upper_limit(0, T::from(background), cl).unwrap();
            assert!((up - exact).abs() <= T::from(8) * T::EPSILON * exact);
        }
    }
}

#[test]
fn zero_count_closed_form() {
    zero_count::<f64>();
    zero_count::<f32>();
}

#[test]
fn upper_limit_solves_cls_equation() {
    for n in [0, 3, 10] {
        for cl in [0.5_f64, 0.9, 0.95, 0.99] {
            let up = cls_upper_limit(n, 2.0, cl).unwrap();
            let [_, _, value] = cls_values(n, up, 2.0).unwrap();
            assert!((value - (1.0 - cl)).abs() <= 1e-13);
        }
    }
}

fn band_order<T: Float>() {
    for b in [T::from(3), T::from(10)] {
        let bands = cls_expected_limits(b, T::from_f64(0.95)).unwrap();
        for (lower, upper) in bands.iter().zip(bands.iter().skip(1)) {
            assert!(lower < upper);
        }
    }
}

#[test]
fn expected_limits_rise() {
    band_order::<f64>();
    band_order::<f32>();
}

#[test]
fn float_types_agree() {
    // Both evaluations use the f32 input; each must satisfy that row's oracle bound.
    let cl = 0.95_f32;
    let narrow = cls_upper_limit(3, 2.0_f32, cl).unwrap();
    sverif_bounds::assert_row("cls_upper_limit", "3_2.0_0.95", 0, narrow);
    let wide = cls_upper_limit(3, 2.0_f64, f64::from(cl)).unwrap();
    sverif_bounds::assert_row("cls_upper_limit", "3_2.0_0.95", 0, f32::from_f64(wide));
}

#[test]
fn input_order_and_no_value() {
    assert!(matches!(
        cls_values(MAX_COUNT + 1, f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        cls_values(0, -1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "s", .. })
    ));
    assert!(matches!(
        cls_values(0, 1e7_f64, 1.0),
        Err(Error::InvalidInput { name: "s", .. })
    ));
    assert!(matches!(
        cls_upper_limit(MAX_COUNT + 1, -1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        cls_upper_limit(0, -1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        cls_expected_limits(0.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        cls_values(0, 0.0_f64, 1000.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        cls_upper_limit(0, 1000.0_f64, 0.95),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        cls_expected_limits(1e7_f64, 0.95),
        Err(Error::NoValue { .. })
    ));
}

/// Given a result outside the generated bound, the CLs comparison must reject it.
#[test]
#[should_panic(expected = "row bound")]
fn float_types_reject_excess_error() {
    let narrow = cls_upper_limit(3, 2.0_f32, 0.95).unwrap();
    // This error is larger than this row's k=16 bound and smaller than the old 64 eps.
    sverif_bounds::assert_row("cls_upper_limit", "3_2.0_0.95", 0, narrow);
    let wrong = narrow * (1.0 + 32.0 * f32::EPSILON);
    sverif_bounds::assert_row("cls_upper_limit", "3_2.0_0.95", 0, wrong);
}
