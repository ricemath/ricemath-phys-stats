//! The on/off problem: a source region with `n_on` counts and a background region with
//! `n_off` counts, the background exposure ratio `alpha = 1 / tau`. The significance of
//! Li and Ma, the profiled background, and the profile likelihood ratio of a signal `s`.
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `check_count("n_on", ..)`,
//! `check_count("n_off", ..)`, then `check_positive("alpha", ..)` or `check_positive("tau",
//! ..)` and `check_nonneg("s", ..)`.
//!
//! Mathematics (design point P14 of `PLAN.md`): the model `n_on ~ Pois(s + b)`,
//! `n_off ~ Pois(tau b)`. At `s` the best `b` (the root of the score equation) is the positive
//! root of `(1 + tau) b^2 + ((1 + tau) s - N) b - n_off s = 0`, `N = n_on + n_off`. The
//! statistic `q(s) = -2 ln(L(s, b(s)) / L(s_hat, b_hat))` is a sum of two terms
//! `n ln(n / e) - n + e = e h(n / e - 1)` (each at least 0), `h(x) = (1 + x) ln(1 + x) - x`.
//! The significance of Li and Ma is the signed root of `q(0)` with `tau = 1 / alpha`.
//!
//! Method (the fixtures were measured with this operation order; write `h` and its helper `g`
//! as private functions of this module, exactly as the module doc of `src/asimov.rs` states
//! them; do not call `crate::asimov`):
//!
//! 1. `li_ma_z`: `n_on + n_off = 0` gives 0. Else `xon = T::from_u32(n_on)`,
//!    `xoff = T::from_u32(n_off)`, `nn = xon + xoff`, `d = xon - alpha * xoff`,
//!    `e_on = (alpha * nn) / (1 + alpha)`, `e_off = nn / (1 + alpha)`,
//!    `x_on = d / (alpha * nn)`, `x_off = -d / nn` (no difference of two rounded expected
//!    counts), `t = e_on * h(x_on) + e_off * h(x_off)`, `z = sqrt(2 * t)` (not finite:
//!    `Error::NoValue`), negated when `d < 0`.
//! 2. `onoff_profile_b`: `xoff = T::from_u32(n_off)`, `nn = T::from_u32(n_on) + xoff`,
//!    `u = 1 + tau`, `bq = u * s - nn`, `disc = bq * bq + ((4 * u) * xoff) * s`,
//!    `r = sqrt(disc)`; `bq <= 0` gives `(r - bq) / (2 * u)`, else
//!    `((2 * xoff) * s) / (bq + r)` (no cancellation in either branch); not finite:
//!    `Error::NoValue`.
//! 3. `onoff_q`: `bb = onoff_profile_b(..)` (with its checks), `e1 = s + bb`,
//!    `e2 = tau * bb`; `term(n, e)` is `e` for `n = 0`, `Error::NoValue` for `e <= 0`, else
//!    `e * h((T::from_u32(n) - e) / e)`; result `2 * (term(n_on, e1) + term(n_off, e2))` (not
//!    finite: `Error::NoValue`).
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, `args` = `n_on, n_off, alpha`
//! or `n_on, n_off, tau, s` (counts with `c.count(i)`); result vector `[value]`.

use crate::error::{Error, check_count, check_nonneg, check_positive, no_value};
use crate::float::Float;

/// The Li-Ma significance of counts `n_on` in the source region and `n_off` in the
/// background region, for the exposure ratio `alpha` (background over source).
///
/// `Z = sign(n_on - alpha n_off) sqrt(2 (e_on h(x_on) + e_off h(x_off)))`, where
/// `h(x) = (1 + x) ln(1 + x) - x`, `N = n_on + n_off`, `e_on = alpha N / (1 + alpha)`,
/// `e_off = N / (1 + alpha)`, `x_on = (n_on - alpha n_off) / (alpha N)` and
/// `x_off = -(n_on - alpha n_off) / N`. Both counts 0 give 0.
///
/// `n_on` and `n_off` are at most [`MAX_COUNT`](crate::MAX_COUNT). `alpha` is finite and
/// above 0.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n_on"` or `"n_off"` above [`MAX_COUNT`](crate::MAX_COUNT);
/// `"alpha"` not finite or not above 0. [`Error::NoValue`] when `Z` is not finite.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_phys_stats::onoff::li_ma_z(0, 0, 0.5_f64), Ok(0.0));
/// let z = ricemath_phys_stats::onoff::li_ma_z(15, 40, 0.25_f64).unwrap();
/// assert!((z - 1.296_083_895_729_438).abs() < 1e-12);
/// ```
pub fn li_ma_z<T: Float>(n_on: u32, n_off: u32, alpha: T) -> Result<T, Error> {
    check_count("n_on", n_on)?;
    check_count("n_off", n_off)?;
    check_positive("alpha", alpha)?;
    if n_on + n_off == 0 {
        return Ok(T::ZERO);
    }
    let xon = T::from_u32(n_on);
    let xoff = T::from_u32(n_off);
    let nn = xon + xoff;
    let d = xon - alpha * xoff;
    let one_alpha = T::ONE + alpha;
    let e_on = (alpha * nn) / one_alpha;
    let e_off = nn / one_alpha;
    let rel_on = d / (alpha * nn);
    let rel_off = -d / nn;
    let t = e_on * h(rel_on) + e_off * h(rel_off);
    let z = finite((T::TWO * t).sqrt())?;
    if d < T::ZERO { Ok(-z) } else { Ok(z) }
}

/// The profiled background `b` of the on/off model at a signal `s`.
///
/// `n_on ~ Pois(s + b)` and `n_off ~ Pois(tau b)`. `b` is the non-negative root of
/// `(1 + tau) b^2 + ((1 + tau) s - N) b - n_off s = 0` with `N = n_on + n_off`, from the
/// stable branch of the quadratic formula.
///
/// `n_on` and `n_off` are at most [`MAX_COUNT`](crate::MAX_COUNT). `tau` is finite and
/// above 0. `s` is finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n_on"` or `"n_off"` above [`MAX_COUNT`](crate::MAX_COUNT);
/// `"tau"` not finite or not above 0; `"s"` not finite or below 0. [`Error::NoValue`]
/// when `b` is not finite.
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_phys_stats::onoff::onoff_profile_b(10, 20, 2.0_f64, 0.0),
///     Ok(10.0)
/// );
/// let b = ricemath_phys_stats::onoff::onoff_profile_b(10, 20, 2.0_f64, 3.0).unwrap();
/// assert!((b - 9.178_908_345_800_274).abs() < 1e-12);
/// ```
pub fn onoff_profile_b<T: Float>(n_on: u32, n_off: u32, tau: T, s: T) -> Result<T, Error> {
    check_count("n_on", n_on)?;
    check_count("n_off", n_off)?;
    check_positive("tau", tau)?;
    check_nonneg("s", s)?;
    let xoff = T::from_u32(n_off);
    let nn = T::from_u32(n_on) + xoff;
    let u = T::ONE + tau;
    let bq = u * s - nn;
    let disc = bq * bq + ((T::from(4) * u) * xoff) * s;
    let r = disc.sqrt();
    let b = if bq <= T::ZERO {
        (r - bq) / (T::TWO * u)
    } else {
        ((T::TWO * xoff) * s) / (bq + r)
    };
    finite(b)
}

/// The profile likelihood-ratio statistic `q(s)` of the on/off model.
///
/// With `b` the profiled background at `s`, `e_on = s + b` and `e_off = tau b`,
/// `q(s) = 2 (e_on h(n_on / e_on - 1) + e_off h(n_off / e_off - 1))` and
/// `h(x) = (1 + x) ln(1 + x) - x`. A term whose count is 0 equals its expected count.
/// `q(s)` is 0 at `s = n_on - n_off / tau` when that signal is at least 0.
///
/// The input rules are the same as [`onoff_profile_b`].
///
/// # Errors
///
/// As [`onoff_profile_b`]. [`Error::NoValue`] also when an expected count is not positive
/// for a positive observed count, or when `q(s)` is not finite.
///
/// # Example
///
/// ```
/// // s = 40 - 100 / 4, the best signal: q is 0.
/// assert_eq!(
///     ricemath_phys_stats::onoff::onoff_q(40, 100, 4.0_f64, 15.0),
///     Ok(0.0)
/// );
/// let q = ricemath_phys_stats::onoff::onoff_q(10, 20, 2.0_f64, 3.0).unwrap();
/// assert!((q - 0.558_111_785_504_650_9).abs() < 1e-12);
/// ```
pub fn onoff_q<T: Float>(n_on: u32, n_off: u32, tau: T, s: T) -> Result<T, Error> {
    let bb = onoff_profile_b(n_on, n_off, tau, s)?;
    let e_on = s + bb;
    let e_off = tau * bb;
    let q = T::TWO * (term(n_on, e_on)? + term(n_off, e_off)?);
    finite(q)
}

/// `g(x) = ln(1 + x) - x`: the power series for `|x| <= 1/2`, otherwise `ln_1p(x) - x`.
fn g<T: Float>(x: T) -> T {
    if x.abs() <= T::HALF {
        let q = -x;
        let mut pw = q * q;
        let mut s = -(pw / T::TWO);
        for k in 3_u16..=200 {
            pw = pw * q;
            let term_k = pw / T::from(k);
            s = s - term_k;
            if term_k.abs() <= s.abs() * T::EPSILON {
                break;
            }
        }
        s
    } else {
        x.ln_1p() - x
    }
}

/// `h(x) = (1 + x) ln(1 + x) - x`, with the value 1 for `x <= -1`.
fn h<T: Float>(x: T) -> T {
    if x <= -T::ONE {
        T::ONE
    } else if x.abs() <= T::HALF {
        x * x + (T::ONE + x) * g(x)
    } else {
        (T::ONE + x) * x.ln_1p() - x
    }
}

/// One Poisson deviance term `e h(n / e - 1)`, or `e` when `n` is 0.
fn term<T: Float>(n: u32, e: T) -> Result<T, Error> {
    if n == 0 {
        return Ok(e);
    }
    if e <= T::ZERO {
        return Err(no_value("the expected count is not positive"));
    }
    Ok(e * h((T::from_u32(n) - e) / e))
}

/// [`Error::NoValue`] when `v` is not finite.
fn finite<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not finite"))
    }
}
