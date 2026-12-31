//! Asimov significances of a counting experiment: the median discovery significance of a
//! signal `s` over a known background `b`, the same with a background uncertainty `sigma_b`,
//! and the median exclusion significance.
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `s` finite and at least 0
//! (`check_nonneg("s", ..)`), `b` finite and above 0 (`check_positive("b", ..)`), `sigma_b`
//! finite and at least 0 (`check_nonneg("sigma_b", ..)`).
//!
//! Mathematics (design point P9 of `PLAN.md`): with `x = s / b`, the discovery significance
//! is `Z0 = sqrt(2 b h(x))`, `h(x) = (1 + x) ln(1 + x) - x`, and the exclusion significance
//! is `Z1 = sqrt(-2 b g(x))`, `g(x) = ln(1 + x) - x`. With a background uncertainty (the
//! profile likelihood of `n ~ Pois(s + b)`, `m ~ Pois(tau b)`, `tau = b / sigma_b^2`, at the
//! Asimov data `n = s + b`, `m = tau b`):
//! `Z0^2 / 2 = (s + b) ln(1 + A) - C ln(1 + B)` with `D = b^2 + (s + b) sigma_b^2`,
//! `A = s b / D`, `B = sigma_b^2 s / (b (b + sigma_b^2))`, `C = b^2 / sigma_b^2`.
//!
//! Method (the fixtures were measured with this operation order; `g` and `h` are private
//! functions of this module):
//!
//! 1. `g(x)`: when `|x| <= 0.5`: `q = -x`, `pw = q * q`, `s = -(pw / 2)`; then for
//!    `k = 3, 4, ..., 200`: `pw = pw * q`, `t = pw / T::from(k)`, `s = s - t`, stop after the
//!    step where `|t| <= |s| eps`. Else `ln_1p(x) - x`.
//! 2. `h(x)`: `x <= -1` gives 1; `|x| <= 0.5` gives `x * x + (1 + x) * g(x)`; else
//!    `(1 + x) * ln_1p(x) - x`. (The direct form `(1 + x) ln(1 + x) - x` loses all digits for
//!    small `x`: the fixtures have `s / b = 1e-12`.)
//! 3. `asimov_discovery_z`: `x = s / b` (not finite: `Error::NoValue`), then
//!    `sqrt(2 * (b * h(x)))` (not finite: `Error::NoValue`).
//! 4. `asimov_exclusion_z`: `x = s / b` (as above), then `sqrt(-(2 * (b * g(x))))`.
//! 5. `asimov_discovery_z_unc`: `s2 = sigma_b * sigma_b`; when `s2 <= 0` (also by underflow)
//!    the result is `asimov_discovery_z(s, b)`. Else `sb = s + b`, `d = b * b + sb * s2`,
//!    `a = (s * b) / d`, `c = b + s2`, `bb = (s2 * s) / (b * c)`, `cc = (b * b) / s2`. When
//!    `s <= 0.5 * b`: `hh = s * b`, `lead = (hh * hh) / (d * c)`,
//!    `q2 = (lead + sb * g(a)) - cc * g(bb)` (the terms of first order cancel exactly in
//!    `lead`); else `q2 = sb * ln_1p(a) - cc * ln_1p(bb)`. Then `q2 = max(q2, 0)` and the
//!    result is `sqrt(2 * q2)` (not finite: `Error::NoValue`).
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, `args` = `s, b` or
//! `s, b, sigma_b` (read with `c.arg(i)`); result vector `[z]`.

use crate::error::{Error, check_nonneg, check_positive, no_value};
use crate::float::Float;

/// Tells you how strong a signal of size `s` over a background `b` will look on average. You need
/// it to plan an experiment.
///
/// The median discovery significance of a signal `s` over a known background `b`:
/// `Z0 = sqrt(2 b h(s / b))`, with `h(x) = (1 + x) ln(1 + x) - x`.
///
/// `s` must be finite and at least 0. `b` must be finite and above 0.
///
/// # Usage
///
/// Estimate median discovery sensitivity before observing data; use
/// [`asimov_discovery_z_unc`] when the background has an uncertainty.
/// `s` and `b` are expected event counts: finite `s >= 0` and finite `b > 0`.
/// The result is a one-sided significance in Gaussian standard deviations.
/// Do not supply an observed count as `s`, or use a zero background.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"s"` or `"b"` when that input is outside its domain.
/// [`Error::NoValue`] when `s / b` overflows or the significance is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asimov_discovery_z;
/// assert_eq!(
///     asimov_discovery_z(0.0_f64, 1.0),
///     Ok(0.0)
/// );
/// let z = asimov_discovery_z(1.0_f64, 1.0).unwrap();
/// assert!((z - 0.878_970_262_432_001_3).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`asimov_discovery_z_unc`] when the background is uncertain. Use [`asimov_exclusion_z`] to
/// plan a limit. After you have data, use [`crate::discovery_p_value`]. To read more, see
/// [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).
///
/// # See also
///
/// [`asimov_discovery_z_unc`] includes background uncertainty;
/// [`asimov_exclusion_z`] estimates exclusion sensitivity.
///
/// # References
///
/// Method: `docs/methods/asimov.md#asimov_discovery_z`.
/// Source: Cowan et al. (2011): no locator yet; not read.
pub fn asimov_discovery_z<T: Float>(s: T, b: T) -> Result<T, Error> {
    check_nonneg("s", s)?;
    check_positive("b", b)?;
    let x = finite_or(s / b, "s / b is not finite")?;
    finite_or(
        (T::TWO * (b * h(x))).sqrt(),
        "the significance is not finite",
    )
}

/// Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need
/// it when you know `b` only roughly.
///
/// The median discovery significance of a signal `s` over a background `b` whose uncertainty
/// is `sigma_b`.
///
/// With `D = b^2 + (s + b) sigma_b^2`, `A = s b / D`, `B = sigma_b^2 s / (b (b + sigma_b^2))`
/// and `C = b^2 / sigma_b^2`, the significance is
/// `Z0 = sqrt(2 ((s + b) ln(1 + A) - C ln(1 + B)))`. A zero uncertainty (also when
/// `sigma_b^2` underflows) gives [`asimov_discovery_z`] bit for bit.
///
/// `s` and `sigma_b` must be finite and at least 0. `b` must be finite and above 0.
///
/// # Usage
///
/// Estimate median discovery sensitivity with an absolute background uncertainty;
/// use [`asimov_discovery_z`] when the background is known exactly.
/// `s`, `b`, and `sigma_b` are in event counts: finite `s >= 0`, `b > 0`,
/// and `sigma_b >= 0`. The result is in Gaussian standard deviations.
/// Supply the uncertainty itself, not its variance or a relative fraction.
/// A zero uncertainty, including a squared uncertainty that underflows, uses
/// [`asimov_discovery_z`] and gives the same bits.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"s"`, `"b"` or `"sigma_b"` when that input is outside
/// its domain. [`Error::NoValue`] when `s / b` overflows or the significance is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asimov_discovery_z;
/// use ricemath_phys_stats::asimov_discovery_z_unc;
/// let plain = asimov_discovery_z(5.0_f64, 10.0).unwrap();
/// let same = asimov_discovery_z_unc(5.0_f64, 10.0, 0.0).unwrap();
/// assert_eq!(same.to_bits(), plain.to_bits());
/// let z = asimov_discovery_z_unc(5.0_f64, 10.0, 1.0).unwrap();
/// assert!((z - 1.392_856_005_462_570_7).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// This function extends [`asimov_discovery_z`] to an uncertain background. Compare with
/// [`asimov_exclusion_z`] for planning a limit. To read more, see [profile
/// likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Profile_likelihood).
///
/// # See also
///
/// [`asimov_discovery_z`] assumes a known background;
/// [`asimov_exclusion_z`] estimates exclusion with a known background.
///
/// # References
///
/// Method: `docs/methods/asimov.md#asimov_discovery_z_unc`.
/// Source: Cowan et al. (2011): no locator yet; not read.
/// Source: Cowan (2012): no locator yet; not read.
pub fn asimov_discovery_z_unc<T: Float>(s: T, b: T, sigma_b: T) -> Result<T, Error> {
    check_nonneg("s", s)?;
    check_positive("b", b)?;
    check_nonneg("sigma_b", sigma_b)?;
    let s2 = sigma_b * sigma_b;
    if s2 <= T::ZERO {
        return asimov_discovery_z(s, b);
    }
    let sb = s + b;
    let d = b * b + sb * s2;
    let a = (s * b) / d;
    let c = b + s2;
    let bb = (s2 * s) / (b * c);
    let cc = (b * b) / s2;
    let q2 = if s <= T::HALF * b {
        let hh = s * b;
        let lead = (hh * hh) / (d * c);
        (lead + sb * g(a)) - cc * g(bb)
    } else {
        sb * a.ln_1p() - cc * bb.ln_1p()
    };
    let q2 = q2.max(T::ZERO);
    finite_or((T::TWO * q2).sqrt(), "the significance is not finite")
}

/// Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`.
/// You need it to plan a limit search.
///
/// The median exclusion significance of a signal `s` over a known background `b`:
/// `Z1 = sqrt(-2 b g(s / b))`, with `g(x) = ln(1 + x) - x`.
///
/// `s` must be finite and at least 0. `b` must be finite and above 0.
///
/// # Usage
///
/// Estimate median exclusion sensitivity under the background-only expectation;
/// use [`asimov_discovery_z`] for median discovery sensitivity instead.
/// `s` and `b` are expected event counts: finite `s >= 0` and finite `b > 0`.
/// The result is a one-sided significance in Gaussian standard deviations.
/// A zero signal gives zero significance; a zero background is invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"s"` or `"b"` when that input is outside its domain.
/// [`Error::NoValue`] when `s / b` overflows or the significance is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asimov_exclusion_z;
/// assert_eq!(
///     asimov_exclusion_z(0.0_f64, 1.0),
///     Ok(0.0)
/// );
/// let z = asimov_exclusion_z(0.5_f64, 1.0).unwrap();
/// assert!((z - 0.434_821_553_954_804_8).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`asimov_discovery_z`] to plan a discovery instead. For the expected limit as a signal size,
/// use [`crate::cls_expected_limits`]. To read more, see [likelihood-ratio
/// test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).
///
/// # See also
///
/// [`asimov_discovery_z`] estimates discovery sensitivity;
/// [`crate::cls_expected_limits`] forecasts exclusion limits and bands.
///
/// # References
///
/// Method: `docs/methods/asimov.md#asimov_exclusion_z`.
/// Source: Cowan et al. (2011): no locator yet; not read.
pub fn asimov_exclusion_z<T: Float>(s: T, b: T) -> Result<T, Error> {
    check_nonneg("s", s)?;
    check_positive("b", b)?;
    let x = finite_or(s / b, "s / b is not finite")?;
    finite_or(
        (-(T::TWO * (b * g(x)))).sqrt(),
        "the significance is not finite",
    )
}

/// `ln(1 + x) - x`, by the series for `|x| <= 0.5`.
fn g<T: Float>(x: T) -> T {
    if x.abs() <= T::HALF {
        let q = -x;
        let mut pw = q * q;
        let mut sum = -(pw / T::TWO);
        for k in 3_u16..=200 {
            pw = pw * q;
            let t = pw / T::from(k);
            sum = sum - t;
            if t.abs() <= sum.abs() * T::EPSILON {
                break;
            }
        }
        sum
    } else {
        x.ln_1p() - x
    }
}

/// `(1 + x) ln(1 + x) - x` for `x >= -1`, stable for small `x`.
fn h<T: Float>(x: T) -> T {
    if x <= -T::ONE {
        T::ONE
    } else if x.abs() <= T::HALF {
        x * x + (T::ONE + x) * g(x)
    } else {
        (T::ONE + x) * x.ln_1p() - x
    }
}

/// [`Error::NoValue`] with `reason` when `v` is not finite.
fn finite_or<T: Float>(v: T, reason: &'static str) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value(reason))
    }
}

include!("asimov_u.rs");

#[rustfmt::skip]
#[path = "generated/asimov.rs"]
mod forms;
pub use forms::*;
