//! The private bracketing solver of the limit rows (crate-internal).
//!
//! Design point P7 (`PLAN.md`). [`root_decreasing`] finds the root of a function that falls
//! with its argument (a probability that falls with the mean, minus a level). It doubles the
//! upper end until the function is not above 0, then halves the bracket until no value of the
//! type lies between its ends. The result is the smallest probe with `f <= 0`, so it is the
//! same bits on every platform when `f` is.
//!
//! Method (the fixtures were measured with this operation order):
//!
//! 1. `flo = f(lo)`; when `flo` is not above 0, the result is `lo`.
//! 2. `hi = start`; while `f(hi) > 0`: `lo = hi`, `hi = hi * 2`; when `hi` is not finite,
//!    `Error::NoValue`.
//! 3. Up to 4096 times: `mid = lo + (hi - lo) * 0.5`; stop when `mid <= lo` or `mid >= hi`;
//!    `f(mid) > 0` gives `lo = mid`, else `hi = mid`.
//! 4. The result is `hi`.
//!
//! An `f` value that is `NaN` gives `Error::NoValue`; an error of `f` is returned as it is.

use crate::error::{Error, no_value};
use crate::float::Float;

/// The root of a function `f` that falls with its argument, in `[lo, inf)`, with the first
/// probe of the upper end at `start > lo` (crate-internal).
pub(crate) fn root_decreasing<T, F>(mut f: F, lo: T, start: T) -> Result<T, Error>
where
    T: Float,
    F: FnMut(T) -> Result<T, Error>,
{
    let mut value = |x: T| -> Result<T, Error> {
        let v = f(x)?;
        if v.is_nan() {
            Err(no_value("the function of the root search is NaN"))
        } else {
            Ok(v)
        }
    };
    if value(lo)? <= T::ZERO {
        return Ok(lo);
    }
    let mut lo = lo;
    let mut hi = start;
    while value(hi)? > T::ZERO {
        lo = hi;
        hi = hi * T::TWO;
        if !hi.is_finite() {
            return Err(no_value("the root search found no upper end"));
        }
    }
    for _ in 0..4096 {
        let mid = lo + (hi - lo) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        if value(mid)? > T::ZERO {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(hi)
}

#[cfg(test)]
mod tests {
    use super::root_decreasing;
    use crate::{Error, Float};

    #[test]
    fn roots_of_simple_functions() {
        assert_eq!(root_decreasing(|x: f64| Ok(2.0 - x), 0.0, 1.0), Ok(2.0));
        assert_eq!(root_decreasing(|x: f64| Ok(-x), 0.0, 1.0), Ok(0.0));
        let r = root_decreasing(|x: f64| Ok(Float::exp(-x) - 0.5), 0.0, 1.0).unwrap();
        let ln2 = Float::ln(2.0_f64);
        assert!(Float::abs(r - ln2) <= 2.0 * f64::EPSILON * ln2);
        let r = root_decreasing(|x: f32| Ok(1e6 - x * x), 0.0, 1.0).unwrap();
        assert!(Float::abs(r - 1000.0) <= 1e-4);
    }

    #[test]
    fn faults() {
        assert!(matches!(
            root_decreasing(|_: f64| Ok(1.0), 0.0, 1.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            root_decreasing(|_: f32| Ok(f32::NAN), 0.0, 1.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            root_decreasing(
                |_: f64| Err(Error::InvalidInput {
                    name: "x",
                    reason: "r"
                }),
                0.0,
                1.0
            ),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }

    /// Given adjacent ends, bisection returns the upper end without evaluating either again.
    #[test]
    fn adjacent_bracket_has_no_extra_evaluations() {
        for (lo, hi) in [
            (1.0_f64, f64::from_bits(1.0_f64.to_bits() + 1)),
            (
                f64::from_bits(1.0_f64.to_bits() + 1),
                f64::from_bits(1.0_f64.to_bits() + 2),
            ),
        ] {
            let mut calls = 0;
            let result = root_decreasing(
                |x: f64| {
                    calls += 1;
                    assert!(
                        calls <= 2,
                        "an adjacent bracket needs only its two endpoints"
                    );
                    Ok(if x <= lo { 1.0 } else { -1.0 })
                },
                lo,
                hi,
            )
            .unwrap();
            assert_eq!(result.to_bits(), hi.to_bits());
            assert_eq!(calls, 2);
        }
    }

    /// Given an exactly representable zero, it remains the upper bracket endpoint.
    #[test]
    fn exact_zero_is_the_smallest_nonpositive_probe() {
        let mut calls = 0;
        let result = root_decreasing(
            |x: f64| {
                calls += 1;
                Ok(1.0 - x)
            },
            0.0,
            2.0,
        )
        .unwrap();
        assert_eq!(result.to_bits(), 1.0_f64.to_bits());
        // Two endpoints, the exact root, then 53 positive probes before adjacency.
        assert_eq!(calls, 56);
    }

    /// Given no crossing, doubling reaches overflow in the exponent range of each type.
    #[test]
    fn no_upper_end_has_bounded_evaluations() {
        fn check<T: Float>(expected_calls: u16) {
            let mut calls = 0_u16;
            let result = root_decreasing(
                |_: T| {
                    calls += 1;
                    assert!(calls <= expected_calls, "bracketing must reach overflow");
                    Ok(T::ONE)
                },
                T::ZERO,
                T::ONE,
            );
            assert!(matches!(result, Err(Error::NoValue { .. })));
            assert_eq!(calls, expected_calls);
        }

        // One lower probe plus powers of two through the largest finite exponent.
        check::<f64>(1025);
        check::<f32>(129);
    }
}
