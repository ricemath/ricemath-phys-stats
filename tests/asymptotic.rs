//! Fixture replay (routes O and X) and properties (route P) of asymptotic likelihood laws.

mod common;

use ricemath_phys_stats::asymptotic::{
    cls_from_q, expected_cls_limit, p_value_from_q, p_value_q_tilde,
};
use ricemath_phys_stats::normal::{normal_sf, z_from_p};
use ricemath_phys_stats::{Error, Float};

fn replay<T: Float>(
    name: &str,
    f: impl Fn(&common::Case) -> Result<Vec<T>, Error>,
    expected: (usize, usize),
) {
    let r = common::replay::<T, _>(name, f).unwrap();
    assert_eq!((r.rows, r.error_rows), expected);
}

#[test]
fn replay_p_value_from_q_f64() {
    replay::<f64>(
        "p_value_from_q",
        |c| Ok(p_value_from_q(c.arg(0))?.to_vec()),
        (23, 3),
    );
}

#[test]
fn replay_p_value_from_q_f32() {
    replay::<f32>(
        "p_value_from_q",
        |c| Ok(p_value_from_q(c.arg(0))?.to_vec()),
        (21, 3),
    );
}

#[test]
fn replay_p_value_q_tilde_f64() {
    replay::<f64>(
        "p_value_q_tilde",
        |c| Ok(p_value_q_tilde(c.arg(0), c.arg(1))?.to_vec()),
        (23, 3),
    );
}

#[test]
fn replay_p_value_q_tilde_f32() {
    replay::<f32>(
        "p_value_q_tilde",
        |c| Ok(p_value_q_tilde(c.arg(0), c.arg(1))?.to_vec()),
        (19, 3),
    );
}

#[test]
fn replay_cls_from_q_f64() {
    replay::<f64>(
        "cls_from_q",
        |c| Ok(vec![cls_from_q(c.arg(0), c.arg(1))?]),
        (12, 3),
    );
}

#[test]
fn replay_cls_from_q_f32() {
    replay::<f32>(
        "cls_from_q",
        |c| Ok(vec![cls_from_q(c.arg(0), c.arg(1))?]),
        (12, 3),
    );
}

#[test]
fn replay_expected_cls_limit_f64() {
    replay::<f64>(
        "expected_cls_limit",
        |c| Ok(vec![expected_cls_limit(c.arg(0), c.arg(1), c.arg(2))?]),
        (12, 3),
    );
}

#[test]
fn replay_expected_cls_limit_f32() {
    replay::<f32>(
        "expected_cls_limit",
        |c| Ok(vec![expected_cls_limit(c.arg(0), c.arg(1), c.arg(2))?]),
        (12, 3),
    );
}

fn same<T: Float>(a: T, b: T) {
    assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
}

fn half_chi_square<T: Float>() {
    let [p, z] = p_value_from_q(T::from(25)).unwrap();
    same(z, T::from(5));
    same(p, normal_sf(T::from(5)).unwrap());
    let mut last = T::ONE;
    for q in [0, 1, 4, 9, 25, 64] {
        let [p, _] = p_value_from_q(T::from(q)).unwrap();
        assert!(p < last);
        last = p;
    }
}

#[test]
fn half_chi_square_and_monotone_tail() {
    half_chi_square::<f64>();
    half_chi_square::<f32>();
}

fn boundary<T: Float>() {
    for m in [T::HALF, T::ONE, T::TWO, T::from(5)] {
        let r = m * m;
        for q in [T::ZERO, r * T::HALF, r] {
            let a = p_value_from_q(q).unwrap();
            let b = p_value_q_tilde(q, m).unwrap();
            for (a, b) in a.into_iter().zip(b) {
                same(a, b);
            }
        }
        let at = p_value_q_tilde(r, m).unwrap();
        let above = p_value_q_tilde(r * (T::ONE + T::EPSILON), m).unwrap();
        for (a, b) in at.into_iter().zip(above) {
            assert!((a - b).abs() <= T::from(4) * T::EPSILON);
        }
        let [p, z] = p_value_q_tilde(T::TWO * r, m).unwrap();
        same(z, (T::from(3) * r) / (T::TWO * m));
        same(p, normal_sf(z).unwrap());
    }
}

#[test]
fn q_tilde_boundary_and_upper_branch() {
    boundary::<f64>();
    boundary::<f32>();
}

fn cls_order<T: Float>() {
    let mut last = T::ONE + T::ONE;
    for qa in [0, 1, 4, 9, 25] {
        let cls = cls_from_q(T::from(4), T::from(qa)).unwrap();
        assert!(cls > T::ZERO && cls <= T::ONE && cls < last);
        last = cls;
    }
}

#[test]
fn cls_bounded_and_decreases_with_asimov_q() {
    cls_order::<f64>();
    cls_order::<f32>();
}

fn bands<T: Float>() {
    let median = expected_cls_limit(T::ONE, T::from_f64(0.95), T::ZERO).unwrap();
    let z = z_from_p(T::from_f64(0.025)).unwrap();
    assert!((median - z).abs() <= T::from(4) * T::EPSILON);
    let mut last = T::ZERO;
    for n in [-2.0, -1.0, 0.0, 1.0, 2.0] {
        let limit = expected_cls_limit(T::ONE, T::from_f64(0.95), T::from_f64(n)).unwrap();
        assert!(limit > last);
        same(
            expected_cls_limit(T::TWO, T::from_f64(0.95), T::from_f64(n)).unwrap(),
            T::TWO * limit,
        );
        last = limit;
    }
}

#[test]
fn median_and_expected_band_order() {
    bands::<f64>();
    bands::<f32>();
}

fn errors<T: Float>() {
    assert!(matches!(
        p_value_q_tilde(-T::ONE, T::ZERO),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        cls_from_q(-T::ONE, T::NAN),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        expected_cls_limit(T::ZERO, T::NAN, T::NAN),
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
    assert!(matches!(
        expected_cls_limit(T::ONE, T::ONE, T::NAN),
        Err(Error::InvalidInput { name: "cl", .. })
    ));
    assert!(matches!(
        expected_cls_limit(T::ONE, T::HALF, T::INFINITY),
        Err(Error::InvalidInput {
            name: "n_sigma",
            ..
        })
    ));
    assert!(matches!(
        p_value_q_tilde(T::MAX, T::MIN_POSITIVE),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        cls_from_q(T::MAX, T::ZERO),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        expected_cls_limit(T::ONE, T::HALF, -T::from(100)),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        expected_cls_limit(T::MAX, T::from_f64(0.95), T::ZERO),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn input_order_and_unrepresentable_results() {
    errors::<f64>();
    errors::<f32>();
}
