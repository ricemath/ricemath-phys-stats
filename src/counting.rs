//! The significance of an observed count `n` over a known background `b`: the Poisson
//! p-value and its significance, the likelihood-ratio significance, and the count needed for
//! a discovery at a given significance.
//!
//! Design point P10 (`PLAN.md`). Inputs are checked first in this order (helpers of
//! `crate::error`): `discovery_p_value`: `n` at least 1 and at most `MAX_COUNT` (both
//! `crate::error::invalid("n", ..)`), then `b`: `check_positive("b", ..)` and
//! `check_mean("b", ..)`. `lr_discovery_z`: `check_count("n", ..)`, then `b` as above.
//! `discovery_count`: `b` as above, then `check_positive("z", ..)`.
//!
//! The p-value of `n` is `p = P(N >= n; b)` and `Z = Phi^-1(1 - p)`; the likelihood-ratio
//! significance is the signed root of `q0 = 2 (n ln(n / b) - n + b) = 2 b h(x)`,
//! `x = (n - b) / b`, `h(x) = (1 + x) ln(1 + x) - x`.
//!
//! Method (the fixtures were measured with this operation order):
//!
//! 1. `discovery_p_value`: `p = crate::poisson::sf(n, b)`; when `p` is below
//!    `T::MIN_POSITIVE` or not below 1: `Error::NoValue`; else `[p, z_from_p(p)]` with
//!    `crate::normal::z_from_p`.
//! 2. `lr_discovery_z`: `n = 0` gives `-sqrt(2 * b)`. Else `x = (T::from_u32(n) - b) / b`
//!    (not finite: `Error::NoValue`), `z = sqrt(2 * (b * h(x)))` (not finite:
//!    `Error::NoValue`), negated when `x < 0`. `h` and its helper `g` are private
//!    functions of this module (the series of `g` for `|x| <= 0.5`; `h` by
//!    `x * x + (1 + x) * g(x)` for `|x| <= 0.5`, `(1 + x) * ln_1p(x) - x` above, 1 for
//!    `x <= -1`). This module does not call `crate::asimov`.
//! 3. `discovery_count`: `p0 = crate::normal::sf(z)`. `hi = 1`, `lo = 0`; while
//!    `crate::poisson::sf(hi, b) > p0`: `lo = hi`, `hi = 2 * hi` (when `hi > MAX_COUNT`:
//!    `Error::NoValue`). Then while `hi - lo > 1`: `mid = lo + (hi - lo) / 2`;
//!    `sf(mid, b) <= p0` gives `hi = mid`, else `lo = mid`. The result is `hi`: the smallest
//!    `n >= 1` with `P(N >= n; b) <= Q(z)`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `args` = `n, b` or `b, z`
//! for `discovery_count`. Result vectors `[p, z]`, `[z]` and `[n]`.

use crate::error::{Error, MAX_COUNT, check_count, check_mean, check_positive, invalid, no_value};
use crate::float::Float;
use crate::normal::{sf as normal_sf, z_from_p};
use crate::poisson::sf;

/// Tells you how likely it is that the background alone gives `n` events or more. You need it to
/// say how surprising your count is.
///
/// The Poisson p-value and significance of `n` events over a known background `b`:
/// `p = P(N >= n; b)` and `Z = Phi^-1(1 - p)`.
///
/// `n` is at least 1 and at most [`MAX_COUNT`]. `b` is finite, above 0 and
/// at most [`MAX_MEAN`].
///
/// # Usage
///
/// Assess an observed count using the exact Poisson upper tail; use
/// [`lr_discovery_z`] for the signed likelihood-ratio significance instead.
/// `n` is an observed event count in `[1, 10^6]`; `b` is a finite expected
/// background count in `(0, 10^7]`. Returns `[p, Z]`, a dimensionless p-value
/// and a one-sided significance in Gaussian standard deviations.
/// Zero observed events are invalid here; use [`crate::poisson_sf`] for that tail.
/// Use `f64` for tails below the smallest positive normal `f32` value;
/// a tail rounded to one also has no finite significance here.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` below 1 or above [`MAX_COUNT`]; `"b"` not
/// finite, not above 0, or above [`MAX_MEAN`]. [`Error::NoValue`] when `p`
/// is below the smallest positive normal value of the type or not below 1.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::discovery_p_value;
/// let [p, z] = discovery_p_value(10, 3.2_f64).unwrap();
/// assert!((p - 1.762e-3).abs() < 1e-6);
/// assert!((z - 2.918).abs() < 1e-3);
/// ```
///
/// # How it fits
///
/// This function calls [`crate::poisson_sf`] and [`crate::z_from_p`] for you. Use
/// [`lr_discovery_z`] for a smooth likelihood-ratio significance, and [`discovery_count`] to plan
/// how many events you need. To read more, see [p-value](https://en.wikipedia.org/wiki/P-value).
///
/// # See also
///
/// [`lr_discovery_z`] gives the signed likelihood-ratio significance;
/// [`discovery_count`] finds the count required for a target significance.
///
/// # References
///
/// Method: `docs/methods/counting.md#discovery_p_value`.
/// The definition or the derivation is in the method section.
pub fn discovery_p_value<T: Float>(n: u32, b: T) -> Result<[T; 2], Error> {
    if n < 1 {
        return Err(invalid("n", "must be at least 1"));
    }
    if n > MAX_COUNT {
        return Err(invalid("n", "must be at most 1e6"));
    }
    check_positive("b", b)?;
    check_mean("b", b)?;
    let p = sf(n, b);
    if p < T::MIN_POSITIVE || p >= T::ONE {
        return Err(no_value(
            "the p-value is below the smallest normal value or not below 1",
        ));
    }
    Ok([p, z_from_p(p)?])
}

/// Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need
/// it for a quick, smooth significance.
///
/// The likelihood-ratio significance of `n` events over a known background `b`:
/// `sign(n - b) * sqrt(2 (n ln(n / b) - n + b))`, and `-sqrt(2 b)` when `n` is 0.
///
/// `n` is at most [`MAX_COUNT`]. `b` is finite, above 0 and at most
/// [`MAX_MEAN`].
///
/// # Usage
///
/// Use the signed likelihood-ratio significance for an observed event count;
/// use [`discovery_p_value`] for an exact Poisson p-value and its Gaussian transform.
/// `n` is an observed count in `[0, 10^6]`; `b` is a finite expected background
/// count in `(0, 10^7]`. The result is in Gaussian standard deviations.
/// A deficit gives a negative value, rather than a discovery; zero background
/// is invalid even when the observed count is zero.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`]; `"b"` not finite,
/// not above 0, or above [`MAX_MEAN`]. [`Error::NoValue`] when the excess
/// ratio or the significance is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::lr_discovery_z;
/// assert_eq!(
///     lr_discovery_z(0, 2.0_f64),
///     Ok(-2.0)
/// );
/// assert_eq!(
///     lr_discovery_z(3, 3.0_f64),
///     Ok(0.0)
/// );
/// ```
///
/// # How it fits
///
/// Use [`discovery_p_value`] for the exact Poisson tail. The expected value of this statistic for a
/// planned signal is [`crate::asimov_discovery_z`]. To read more, see [likelihood-ratio
/// test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).
///
/// # See also
///
/// [`discovery_p_value`] uses the exact Poisson tail;
/// [`crate::asimov_discovery_z`] estimates median discovery sensitivity.
///
/// # References
///
/// Method: `docs/methods/counting.md#lr_discovery_z`.
/// Source: Cowan et al. (2011): no locator yet; not read.
pub fn lr_discovery_z<T: Float>(n: u32, b: T) -> Result<T, Error> {
    check_count("n", n)?;
    check_positive("b", b)?;
    check_mean("b", b)?;
    if n == 0 {
        return Ok(-(T::TWO * b).sqrt());
    }
    let x = (T::from_u32(n) - b) / b;
    if !x.is_finite() {
        return Err(no_value("the excess ratio is not finite"));
    }
    let z = (T::TWO * (b * h(x))).sqrt();
    if !z.is_finite() {
        return Err(no_value("the likelihood-ratio significance is not finite"));
    }
    Ok(if x < T::ZERO { -z } else { z })
}

/// Tells you the smallest count that would be a discovery at significance `z` over a background
/// `b`. You need it to know how many events you must see.
///
/// The smallest count `n >= 1` with `P(N >= n; b) <= Q(z)`: how many events a known
/// background `b` needs to reach the one-sided significance `z`.
///
/// `b` is finite, above 0 and at most [`MAX_MEAN`]. `z` is finite and
/// above 0. The search counts with integers only.
///
/// # Usage
///
/// Plan the smallest observed event count reaching a target discovery significance;
/// use [`discovery_p_value`] to assess a count already observed.
/// `b` is a finite expected background count in `(0, 10^7]`; `z` is a finite,
/// positive one-sided significance in Gaussian standard deviations.
/// The result is an integer event count bounded by `10^6`.
/// Supply a significance, not its p-value; zero background is invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"b"` not finite, not above 0, or above [`MAX_MEAN`];
/// `"z"` not finite or not above 0. [`Error::NoValue`] when the count would pass
/// [`MAX_COUNT`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::discovery_count;
/// assert_eq!(
///     discovery_count(1.0_f64, 5.0),
///     Ok(10)
/// );
/// ```
///
/// # How it fits
///
/// This is the planning counterpart of [`discovery_p_value`]: that function judges a count, and
/// this one tells you the count you need. For a planned signal size, see
/// [`crate::asimov_discovery_z`]. To read more, see [Poisson
/// distribution](https://en.wikipedia.org/wiki/Poisson_distribution).
///
/// # See also
///
/// [`discovery_p_value`] assesses an observed count;
/// [`crate::asimov_discovery_z`] forecasts median sensitivity for a signal mean.
///
/// # References
///
/// Method: `docs/methods/counting.md#discovery_count`.
/// The definition or the derivation is in the method section.
pub fn discovery_count<T: Float>(b: T, z: T) -> Result<u32, Error> {
    check_positive("b", b)?;
    check_mean("b", b)?;
    check_positive("z", z)?;
    let p0 = normal_sf(z);
    let mut hi = 1_u32;
    let mut lo = 0_u32;
    while sf(hi, b) > p0 {
        lo = hi;
        hi *= 2;
        if hi > MAX_COUNT {
            return Err(no_value("the discovery count passes 1e6"));
        }
    }
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if sf(mid, b) <= p0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Ok(hi)
}

/// `ln(1 + x) - x`: the series for `|x| <= 0.5`, otherwise `ln_1p(x) - x`.
fn g<T: Float>(x: T) -> T {
    if x.abs() <= T::HALF {
        let q = -x;
        let mut pw = q * q;
        let mut s = -(pw / T::TWO);
        for k in 3..=200_u16 {
            pw = pw * q;
            let t = pw / T::from(k);
            s = s - t;
            if t.abs() <= s.abs() * T::EPSILON {
                break;
            }
        }
        s
    } else {
        x.ln_1p() - x
    }
}

/// `(1 + x) ln(1 + x) - x` for `x > -1`, and 1 for `x <= -1`.
fn h<T: Float>(x: T) -> T {
    if x <= -T::ONE {
        T::ONE
    } else if x.abs() <= T::HALF {
        x * x + (T::ONE + x) * g(x)
    } else {
        (T::ONE + x) * x.ln_1p() - x
    }
}

include!("counting_u.rs");

#[rustfmt::skip]
#[path = "generated/counting.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::g;

    #[test]
    fn g_outside_the_series_is_negative() {
        // ln(1 + x) < x for x > 0; both wrong operators give a positive value.
        assert!(g(1.0_f64) < 0.0);
        assert!(g(1.0_f32) < 0.0);
    }

    /// The series of `g` agrees with `ln(1 + x) - x` inside `|x| <= 0.5`.
    #[test]
    fn g_series_matches_ln_1p() {
        for x in [-0.5_f64, -0.4, -0.1, 0.05, 0.3, 0.5] {
            let want = libm::log1p(x) - x;
            assert!(((g(x) - want) / want).abs() < 1e-13, "x={x}");
        }
    }
}
