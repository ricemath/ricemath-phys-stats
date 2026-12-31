//! The `CLs` method for a Poisson count with a known background: the values `CLs+b`, `CLb`
//! and `CLs`, the `CLs` upper limit on the signal, and the expected limits (median and the
//! one- and two-sigma bands).
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `cls_values`:
//! `check_count("n", ..)`, `check_nonneg("s", ..)`, `check_mean("b", ..)`, then
//! `check_mean("s", s + b)`. `cls_upper_limit`: `check_count("n", ..)`, `check_mean("b", ..)`,
//! `check_level("cl", ..)`. `cls_expected_limits`: `check_positive("b", ..)`,
//! `check_mean("b", ..)`, `check_level("cl", ..)`.
//!
//! Mathematics (design point P11 of `PLAN.md`): `CLs+b = P(N <= n; s + b)`,
//! `CLb = P(N <= n; b)`, `CLs = CLs+b / CLb`. The upper limit at level `cl` is the `s` with
//! `CLs(s) = 1 - cl`. For a single count it equals the Bayesian upper limit with a flat prior
//! on `s >= 0` (the route S of the fixtures uses this).
//!
//! Method (the fixtures were measured with this operation order):
//!
//! 1. `cls_values`: `clsb = crate::poisson::cdf(n, s + b)`, `clb = cdf(n, b)`; when `clb` is
//!    below `T::MIN_POSITIVE`: `Error::NoValue`; result `[clsb, clb, clsb / clb]`.
//! 2. `cls_upper_limit`: `alpha = 1 - cl`; `clb = cdf(n, b)` (below `T::MIN_POSITIVE`:
//!    `Error::NoValue`); the root of `s -> cdf(n, s + b) / clb - alpha` by
//!    `crate::solve::root_decreasing` from `lo = 0` with the first probe `n + 1`.
//! 3. `cls_expected_limits`: `alpha = 1 - cl`. For the quantiles
//!    `q = normal_cdf(-2), normal_cdf(-1), 0.5, normal_cdf(1), normal_cdf(2)` (with
//!    `crate::normal::normal_cdf` of `-T::TWO`, `-T::ONE`, `T::ONE`, `T::TWO`): the count
//!    `n_q` is the smallest `n = 0, 1, 2, ...` with `cdf(n, b) >= q` (above `MAX_COUNT`:
//!    `Error::NoValue`); the result holds the limits of step 2 at `n_q` for the five
//!    quantiles in this order.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `args` = `n, s, b`, `n, b, cl`
//! or `b, cl` (counts with `c.count(i)`, the rest with `c.arg(i)`). Result vectors `[clsb, clb,
//! cls]`, `[s_up]` and the five limits.

use crate::error::{
    Error, MAX_COUNT, check_count, check_level, check_mean, check_nonneg, check_positive, no_value,
};
use crate::float::Float;
use crate::normal::normal_cdf;
use crate::poisson::cdf;
use crate::solve::root_decreasing;

/// Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`.
/// You need it to test one proposed signal.
///
/// The values `[CLs+b, CLb, CLs]` for a Poisson count `n`, signal `s`, and background `b`:
/// `CLs+b = P(N <= n; s + b)`, `CLb = P(N <= n; b)`, and `CLs = CLs+b / CLb`.
///
/// # Usage
///
/// Evaluate a proposed signal against an observed count; use [`cls_upper_limit`]
/// to solve for the limiting signal instead. The output order is `[CLs+b, CLb, CLs]`.
/// `n` is an observed event count up to `10^6`; `s` and `b` are finite expected
/// event counts with `s >= 0`, `b >= 0`, and `s + b <= 10^7`.
/// These outputs are dimensionless lower-tail probabilities and their ratio.
/// Do not use the discovery upper tail here; zero signal gives `CLs = 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `n` exceeds [`MAX_COUNT`], `s` is nonfinite or negative,
/// or `b` or `s + b` is nonfinite or outside `[0, MAX_MEAN]`.
/// [`Error::NoValue`] when `CLb` is below the type's smallest positive normal value.
/// Inputs are checked in the order `n`, `s`, `b`, then `s + b` (named `"s"`).
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cls_values;
/// assert_eq!(cls_values(0, 0.0_f64, 0.0), Ok([1.0, 1.0, 1.0]));
/// ```
///
/// # How it fits
///
/// Use [`cls_upper_limit`] to solve for the signal that gives a chosen `CLs`.
/// [`crate::discovery_p_value`] uses the upper tail and is for discovery, not exclusion. To read
/// more, see [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)).
///
/// # See also
///
/// [`cls_upper_limit`] solves for an upper bound;
/// [`crate::discovery_p_value`] uses the Poisson upper tail for discovery.
///
/// # References
///
/// Method: `docs/methods/cls.md#cls_values`.
/// Source: Read (2002): no locator yet; not read.
pub fn cls_values<T: Float>(n: u32, s: T, b: T) -> Result<[T; 3], Error> {
    check_count("n", n)?;
    check_nonneg("s", s)?;
    check_mean("b", b)?;
    check_mean("s", s + b)?;
    let signal_background = cdf(n, s + b);
    let background = background_cdf(n, b)?;
    Ok([
        signal_background,
        background,
        signal_background / background,
    ])
}

/// Tells you the largest signal that the data still allows, when you counted `n` events over a
/// background `b`. You need it to publish a limit.
///
/// The upper signal limit `s_up` at confidence level `cl`, solving
/// `P(N <= n; s_up + b) / P(N <= n; b) = 1 - cl`.
///
/// # Usage
///
/// Set a CLs upper bound on an expected signal count from observed events;
/// use [`cls_expected_limits`] for sensitivity before observing data.
/// `n` is an observed event count up to `10^6`; `b` is a finite expected
/// background count in `[0, 10^7]`; `cl` is finite and in `(0, 1)`.
/// The result is in expected event counts. Supply a fractional confidence level,
/// not a percentage or the tail probability `1 - cl`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `n` exceeds [`MAX_COUNT`], `b` is not
/// finite or outside `[0, MAX_MEAN]`, or `cl` is not finite or outside `(0, 1)`.
/// Inputs are checked in the order `n`, `b`, `cl`.
/// [`Error::NoValue`] when the background CDF is below the type's smallest positive
/// normal value, or the root search encounters NaN or has no finite upper bracket.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cls_upper_limit;
/// let up = cls_upper_limit(0, 2.0_f64, 0.5).unwrap();
/// assert!((up - libm::log(2.0)).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`cls_values`] to test one signal value. Use [`cls_expected_limits`] to see the limits that
/// you expect with no signal. With no background in the model, [`crate::upper_limit`] is the
/// classical choice. To read more, see [CLs
/// method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)).
///
/// # See also
///
/// [`cls_values`] evaluates a proposed signal;
/// [`cls_expected_limits`] gives background-only bands;
/// [`crate::upper_limit`] gives a classical Poisson-mean bound without background.
///
/// # References
///
/// Method: `docs/methods/cls.md#cls_upper_limit`.
/// Source: Read (2002): no locator yet; not read.
pub fn cls_upper_limit<T: Float>(n: u32, b: T, cl: T) -> Result<T, Error> {
    check_count("n", n)?;
    check_mean("b", b)?;
    check_level("cl", cl)?;
    upper_at(n, b, T::ONE - cl)
}

/// Tells you the limits that you expect to get when only the background is present. You need it to
/// plan a search or to draw the expected band.
///
/// Expected CLs signal limits at the background Poisson quantile counts for
/// `Phi(-2), Phi(-1), 0.5, Phi(1), Phi(2)`, in that order.
/// Each quantile count is the smallest `n` with `P(N <= n; b) >= q`; each limit solves
/// `CLs(s_up) = 1 - cl`. Discrete counts can give equal neighboring limits.
///
/// # Usage
///
/// Forecast CLs limits under background alone; use [`cls_upper_limit`] for an
/// observed count. Results are expected signal counts, ordered from the minus-two
/// through the plus-two Gaussian-standard-deviation bands, with the median third.
/// `b` is a finite expected background count in `(0, 10^7]`;
/// `cl` is a finite fractional confidence level in `(0, 1)`.
/// Zero background is invalid here. Discrete quantile counts can give equal bands;
/// the quantile count must not exceed `10^6`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `b` is not finite or outside `(0, MAX_MEAN]`, or `cl`
/// is not finite or outside `(0, 1)`. The background is checked before the level.
/// [`Error::NoValue`] when a quantile count exceeds [`MAX_COUNT`],
/// the background CDF is below the type's smallest positive normal value, or the root
/// search encounters NaN or has no finite upper bracket.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cls_expected_limits;
/// let limits = cls_expected_limits(0.001_f64, 0.5).unwrap();
/// for up in limits {
///     assert!((up - libm::log(2.0)).abs() < 1e-14);
/// }
/// ```
///
/// # How it fits
///
/// Use [`cls_upper_limit`] when you have a real count. For the same bands from the large-sample
/// formulas, use [`crate::expected_cls_limit`]. To read more, see [CLs
/// method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)).
///
/// # See also
///
/// [`cls_upper_limit`] uses an observed count;
/// [`crate::expected_cls_limit`] gives asymptotic expected limits.
///
/// # References
///
/// Method: `docs/methods/cls.md#cls_expected_limits`.
/// Source: Read (2002): no locator yet; not read.
pub fn cls_expected_limits<T: Float>(b: T, cl: T) -> Result<[T; 5], Error> {
    check_positive("b", b)?;
    check_mean("b", b)?;
    check_level("cl", cl)?;
    let alpha = T::ONE - cl;
    let quantiles = [
        normal_cdf(-T::TWO)?,
        normal_cdf(-T::ONE)?,
        T::HALF,
        normal_cdf(T::ONE)?,
        normal_cdf(T::TWO)?,
    ];
    let mut limits = [T::ZERO; 5];
    for (limit, q) in limits.iter_mut().zip(quantiles) {
        let mut n = 0;
        while cdf(n, b) < q {
            if n >= MAX_COUNT {
                return Err(no_value("the background quantile count exceeds MAX_COUNT"));
            }
            n += 1;
        }
        *limit = upper_at(n, b, alpha)?;
    }
    Ok(limits)
}

fn background_cdf<T: Float>(n: u32, b: T) -> Result<T, Error> {
    let clb = cdf(n, b);
    if clb < T::MIN_POSITIVE {
        Err(no_value(
            "the background CDF is below the smallest positive normal value",
        ))
    } else {
        Ok(clb)
    }
}

fn upper_at<T: Float>(n: u32, b: T, alpha: T) -> Result<T, Error> {
    let clb = background_cdf(n, b)?;
    root_decreasing(
        |s| Ok(cdf(n, s + b) / clb - alpha),
        T::ZERO,
        T::from_u32(n) + T::ONE,
    )
}

include!("cls_u.rs");

#[rustfmt::skip]
#[path = "generated/cls.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    #[test]
    fn background_cdf_accepts_the_smallest_normal() {
        let b = f32::from_bits(1_136_782_010);
        let p = crate::poisson::cdf(162, b);
        assert_eq!(p.to_bits(), f32::MIN_POSITIVE.to_bits());
        assert_eq!(
            super::background_cdf(162, b).unwrap().to_bits(),
            p.to_bits()
        );
    }
}
