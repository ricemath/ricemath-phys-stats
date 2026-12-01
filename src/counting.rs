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

/// The Poisson p-value and significance of `n` events over a known background `b`:
/// `p = P(N >= n; b)` and `Z = Phi^-1(1 - p)`.
///
/// `n` is at least 1 and at most [`MAX_COUNT`](crate::MAX_COUNT). `b` is finite, above 0 and
/// at most [`MAX_MEAN`](crate::MAX_MEAN).
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` below 1 or above [`MAX_COUNT`](crate::MAX_COUNT); `"b"` not
/// finite, not above 0, or above [`MAX_MEAN`](crate::MAX_MEAN). [`Error::NoValue`] when `p`
/// is below the smallest positive normal value of the type or not below 1.
///
/// # Example
///
/// ```
/// let [p, z] = ricemath_phys_stats::counting::discovery_p_value(10, 3.2_f64).unwrap();
/// assert!((p - 1.762e-3).abs() < 1e-6);
/// assert!((z - 2.918).abs() < 1e-3);
/// ```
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

/// The likelihood-ratio significance of `n` events over a known background `b`:
/// `sign(n - b) * sqrt(2 (n ln(n / b) - n + b))`, and `-sqrt(2 b)` when `n` is 0.
///
/// `n` is at most [`MAX_COUNT`](crate::MAX_COUNT). `b` is finite, above 0 and at most
/// [`MAX_MEAN`](crate::MAX_MEAN).
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT); `"b"` not finite,
/// not above 0, or above [`MAX_MEAN`](crate::MAX_MEAN). [`Error::NoValue`] when the excess
/// ratio or the significance is not finite.
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_phys_stats::counting::lr_discovery_z(0, 2.0_f64),
///     Ok(-2.0)
/// );
/// assert_eq!(
///     ricemath_phys_stats::counting::lr_discovery_z(3, 3.0_f64),
///     Ok(0.0)
/// );
/// ```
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

/// The smallest count `n >= 1` with `P(N >= n; b) <= Q(z)`: how many events a known
/// background `b` needs to reach the one-sided significance `z`.
///
/// `b` is finite, above 0 and at most [`MAX_MEAN`](crate::MAX_MEAN). `z` is finite and
/// above 0. The search counts with integers only.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"b"` not finite, not above 0, or above [`MAX_MEAN`](crate::MAX_MEAN);
/// `"z"` not finite or not above 0. [`Error::NoValue`] when the count would pass
/// [`MAX_COUNT`](crate::MAX_COUNT).
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_phys_stats::counting::discovery_count(1.0_f64, 5.0),
///     Ok(10)
/// );
/// ```
pub fn discovery_count<T: Float>(b: T, z: T) -> Result<u32, Error> {
    check_positive("b", b)?;
    check_mean("b", b)?;
    check_positive("z", z)?;
    let p0 = normal_sf(z);
    let mut hi = 1_u32;
    let mut lo = 0_u32;
    while sf(hi, b) > p0 {
        lo = hi;
        hi = 2 * hi;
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
