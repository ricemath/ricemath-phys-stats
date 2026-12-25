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

use crate::beta::beta_cdf;
use crate::error::{Error, check_count, check_nonneg, check_positive, no_value};
use crate::float::Float;
use crate::normal::z_from_p;

/// Tells you how strong a signal looks when you count `n_on` events in the signal region and
/// `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.
///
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
/// # Usage
///
/// Use for a signed significance when background is measured in an off region;
/// use [`onoff_q`] to test a specified signal instead.
/// Both dimensionless event counts are in `0..=1_000_000`; `alpha` is finite and positive.
/// Here `alpha` scales the off-region mean to the on-region background mean:
/// `b = alpha * E[n_off]`. It is `1 / tau`, not the `tau` used by [`onoff_profile_b`].
/// Both counts zero give zero; a deficit gives a negative significance.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n_on"` or `"n_off"` above [`MAX_COUNT`](crate::MAX_COUNT);
/// `"alpha"` not finite or not above 0. [`Error::NoValue`] when `Z` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::li_ma_z;
/// assert_eq!(li_ma_z(0, 0, 0.5_f64), Ok(0.0));
/// let z = li_ma_z(15, 40, 0.25_f64).unwrap();
/// assert!((z - 1.296_083_895_729_438).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// To test a chosen signal size instead of zero, use [`onoff_q`], which needs `tau = 1 / alpha`.
/// The fitted background comes from [`onoff_profile_b`]. To read more, see [likelihood-ratio
/// test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).
///
/// # See also
///
/// [`onoff_q`] tests a specified signal; [`onoff_profile_b`] estimates its background.
///
/// # References
///
/// Method: `docs/methods/onoff.md#li_ma_z`.
/// Source: Li and Ma (1983): no locator yet; not read.
/// Status: a gap; its source or derivation is not complete.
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

/// Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step
/// in an on/off fit.
///
/// The profiled background `b` of the on/off model at a signal `s`.
///
/// `n_on ~ Pois(s + b)` and `n_off ~ Pois(tau b)`. `b` is the non-negative root of
/// `(1 + tau) b^2 + ((1 + tau) s - N) b - n_off s = 0` with `N = n_on + n_off`, from the
/// stable branch of the quadratic formula.
///
/// `n_on` and `n_off` are at most [`MAX_COUNT`](crate::MAX_COUNT). `tau` is finite and
/// above 0. `s` is finite and at least 0.
///
/// # Usage
///
/// Use to estimate the on-region background mean at a fixed signal `s`;
/// use [`onoff_q`] for the statistic that tests that signal.
/// Both dimensionless event counts are in `0..=1_000_000`; `s` is a finite,
/// nonnegative expected on-region signal count. The result is an expected count.
/// The dimensionless exposure ratio `tau` is finite and positive, with off-region
/// mean `tau * b`. Do not pass `alpha` from [`li_ma_z`]: `tau = 1 / alpha`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n_on"` or `"n_off"` above [`MAX_COUNT`](crate::MAX_COUNT);
/// `"tau"` not finite or not above 0; `"s"` not finite or below 0. [`Error::NoValue`]
/// when `b` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::onoff_profile_b;
/// assert_eq!(
///     onoff_profile_b(10, 20, 2.0_f64, 0.0),
///     Ok(10.0)
/// );
/// let b = onoff_profile_b(10, 20, 2.0_f64, 3.0).unwrap();
/// assert!((b - 9.178_908_345_800_274).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`onoff_q`] calls this function. For many inputs at once, use [`crate::onoff_profile_b_batch`].
/// To read more, see [quadratic formula](https://en.wikipedia.org/wiki/Quadratic_formula).
///
/// # See also
///
/// [`onoff_q`] uses this background in a likelihood ratio; [`li_ma_z`] gives a signed significance.
///
/// # References
///
/// Method: `docs/methods/onoff.md#onoff_profile_b`.
/// The definition or the derivation is in the method section.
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

/// Gives you the test statistic for a signal `s` in an on/off search. You need it to test one
/// signal value.
///
/// The profile likelihood-ratio statistic `q(s)` of the on/off model.
///
/// With `b` the profiled background at `s`, `e_on = s + b` and `e_off = tau b`,
/// `q(s) = 2 (e_on h(n_on / e_on - 1) + e_off h(n_off / e_off - 1))` and
/// `h(x) = (1 + x) ln(1 + x) - x`. A term whose count is 0 equals its expected count.
/// `q(s)` is 0 at `s = n_on - n_off / tau` when that signal is at least 0.
///
/// The input rules are the same as [`onoff_profile_b`].
///
/// # Usage
///
/// Use to test a specified signal `s` with an off-region background measurement;
/// use [`li_ma_z`] for a signed significance at zero signal instead.
/// Both dimensionless event counts are in `0..=1_000_000`; `s` is a finite,
/// nonnegative expected on-region signal count. The returned statistic is dimensionless.
/// `tau` is finite and positive: the off-region mean is `tau * b`, so `tau = 1 / alpha`.
/// Do not interpret `q(s)` as signed; it is zero at a nonnegative best-fit signal.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n_on"` or `"n_off"` above [`MAX_COUNT`](crate::MAX_COUNT);
/// `"tau"` not finite or not above 0; `"s"` not finite or below 0.
/// [`Error::NoValue`] when the profiled background or `q(s)` is not finite,
/// or an expected count is not positive for a positive observed count.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::onoff_q;
/// // s = 40 - 100 / 4, the best signal: q is 0.
/// assert_eq!(
///     onoff_q(40, 100, 4.0_f64, 15.0),
///     Ok(0.0)
/// );
/// let q = onoff_q(10, 20, 2.0_f64, 3.0).unwrap();
/// assert!((q - 0.558_111_785_504_650_9).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// This function calls [`onoff_profile_b`]. Turn the result into a p-value with
/// [`crate::p_value_from_q`]. At zero signal, [`li_ma_z`] gives the signed root. To read more, see
/// [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).
///
/// # See also
///
/// [`onoff_profile_b`] returns the fitted background; [`li_ma_z`] gives the signed root at zero signal.
///
/// # References
///
/// Method: `docs/methods/onoff.md#onoff_q`.
/// Source: Cowan et al. (2011): no locator yet; not read.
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

/// The binomial p-value of the on/off problem without the input checks (crate-internal).
fn p_bi_unchecked<T: Float>(n_on: u32, n_off: u32, tau: T) -> Result<T, Error> {
    if n_on == 0 {
        return Ok(T::ONE);
    }
    let rho = T::ONE / (T::ONE + tau);
    beta_cdf(rho, T::from_u32(n_on), T::from_u32(n_off + 1))
}

/// Gives you the p-value of an on/off measurement when you treat the total count as fixed. You
/// need it when the background region is small and the Poisson form of Li and Ma is not safe.
///
/// The binomial p-value `p = sum_(j = n_on)^(n_tot) C(n_tot, j) rho^j (1 - rho)^(n_tot - j)`
/// with `n_tot = n_on + n_off` and `rho = 1 / (1 + tau)`. It is the regularised incomplete beta
/// function `I_rho(n_on, 1 + n_off)`. Source: Cousins, Linnemann and Tucker,
/// equations (3), (13) and (14) (the text of the task, `read: via`). `n_on = 0` gives 1.
///
/// # Usage
///
/// `n_on` and `n_off` are dimensionless event counts, at most [`MAX_COUNT`](crate::MAX_COUNT).
/// `tau` is the dimensionless ratio of the exposure of the off region to that of the on region
/// (`tau = 1 / alpha`); it is finite and above 0. The result is a probability in `[0, 1]`.
/// Only integer counts are accepted. For the accuracy see `docs/expansion/z-bi-and-gaussian-feldman-cousins.md`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n_on"` or `"n_off"` above [`MAX_COUNT`](crate::MAX_COUNT); `"tau"`
/// not finite or not above 0. [`Error::NoValue`] when the incomplete beta function has no value.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::onoff_p_bi;
/// // n_on = 1, n_off = 0, tau = 1: p = P(K >= 1), K ~ Bin(1, 1/2) = 1/2.
/// let p = onoff_p_bi(1, 0, 1.0_f64).unwrap();
/// assert!((p - 0.5).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`onoff_z_bi`] turns this p-value into a significance. [`li_ma_z`] is the profile-likelihood
/// counterpart; [`crate::beta_cdf`] is the function that this one calls.
///
/// # See also
///
/// [`onoff_z_bi`], [`li_ma_z`].
///
/// # References
///
/// Method: `docs/methods/onoff.md#onoff_p_bi`.
/// The definition or the derivation is in the method section.
/// Status: a gap; its source or derivation is not complete.
pub fn onoff_p_bi<T: Float>(n_on: u32, n_off: u32, tau: T) -> Result<T, Error> {
    check_count("n_on", n_on)?;
    check_count("n_off", n_off)?;
    check_positive("tau", tau)?;
    p_bi_unchecked(n_on, n_off, tau)
}

/// Gives you the significance of an on/off measurement from the binomial p-value. You need it for
/// small counts in the background region.
///
/// `Z = sqrt(2) erfinv(1 - 2 p)` with `p` of [`onoff_p_bi`] (Cousins, Linnemann and Tucker,
/// equations (3), (13) and (14); `read: via` the task text). The function
/// takes `Z` from the normal quantile on the side of the smaller tail, so a `p` of `1e-300` gives
/// a correct `Z`; a `p` above one half is computed from the complementary beta function
/// `I_(1 - rho)(1 + n_off, n_on)` and gives a negative `Z`.
///
/// # Usage
///
/// `n_on` and `n_off` are dimensionless counts, at most [`MAX_COUNT`](crate::MAX_COUNT). `tau` is
/// finite and above 0 (exposure ratio off over on). The result is in standard deviations.
/// `n_on = 0` has `p = 1` and `Z = -infinity`: that is an error, not a value. Use `f64` when
/// `p` falls below `f32::MIN_POSITIVE`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n_on"` or `"n_off"` above [`MAX_COUNT`](crate::MAX_COUNT); `"tau"`
/// not finite or not above 0. [`Error::NoValue`] when `n_on = 0`, or when the smaller tail is
/// below the smallest normal number of the type.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::onoff_z_bi;
/// // p = 1/2 gives Z = 0.
/// let z = onoff_z_bi(1, 0, 1.0_f64).unwrap();
/// assert!(z.abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// This function calls [`onoff_p_bi`] and [`crate::z_from_p`]. Compare [`li_ma_z`].
///
/// # See also
///
/// [`onoff_p_bi`], [`li_ma_z`].
///
/// # References
///
/// Method: `docs/methods/onoff.md#onoff_z_bi`.
/// The definition or the derivation is in the method section.
/// Status: a gap; its source or derivation is not complete.
pub fn onoff_z_bi<T: Float>(n_on: u32, n_off: u32, tau: T) -> Result<T, Error> {
    check_count("n_on", n_on)?;
    check_count("n_off", n_off)?;
    check_positive("tau", tau)?;
    if n_on == 0 {
        return Err(no_value("n_on = 0 gives p = 1 and an infinite negative Z"));
    }
    let p = p_bi_unchecked(n_on, n_off, tau)?;
    let (tail, negate) = if p > T::HALF {
        let q = beta_cdf(
            tau / (T::ONE + tau),
            T::from_u32(n_off + 1),
            T::from_u32(n_on),
        )?;
        (q, true)
    } else {
        (p, false)
    };
    if tail < T::MIN_POSITIVE {
        return Err(no_value(
            "the smaller tail is below the smallest normal number",
        ));
    }
    let z = z_from_p(tail).map_err(|_| no_value("no significance for this tail"))?;
    Ok(if negate { -z } else { z })
}

include!("onoff_u.rs");

#[cfg(test)]
mod tests {
    #[test]
    fn g_outside_the_series_is_negative() {
        // ln(1 + x) < x for x > 0; both wrong operators give a positive value.
        assert!(super::g(1.0_f64) < 0.0);
        assert!(super::g(1.0_f32) < 0.0);
    }
}
