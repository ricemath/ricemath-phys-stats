//! Asymptotic p-values of profile-likelihood test statistics (the half-chi-square laws of
//! Wilks and Wald): the p-value of `q0` or `q_mu`, of `q~_mu` with its boundary, the
//! asymptotic `CLs` from `q_mu` and its Asimov value, and the expected `CLs` limit bands.
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `q` with
//! `check_nonneg("q", ..)`; `mu_over_sigma` with `check_positive("mu_over_sigma", ..)`;
//! `q_asimov` with `check_nonneg("q_asimov", ..)`; `sigma` with `check_positive("sigma", ..)`,
//! `cl` with `check_level("cl", ..)`, `n_sigma` with `check_finite("n_sigma", ..)`.
//!
//! Mathematics (design point P13 of `PLAN.md`): with one parameter of interest and large
//! samples, `q0` and `q_mu` follow a half chi-square law, so `p = 1 - Phi(sqrt q)`. The
//! statistic `q~_mu` with the boundary `mu_hat >= 0` has `p = 1 - Phi(sqrt q)` for
//! `q <= mu^2 / sigma^2` and `p = 1 - Phi((q + mu^2 / sigma^2) / (2 mu / sigma))` above.
//! The asymptotic `CLs = (1 - Phi(sqrt q_mu)) / Phi(sqrt q_mu,A - sqrt q_mu)`; the expected
//! limit for the band `N` is `mu_up = sigma (Phi^-1(1 - alpha Phi(N)) + N)`.
//!
//! Method (the fixtures were measured with this operation order; `sf` is
//! `crate::normal::sf`, `normal_cdf` and `z_from_p` are in `crate::normal`):
//!
//! 1. `p_value_from_q`: `z = sqrt(q)`; result `[sf(z), z]`.
//! 2. `p_value_q_tilde`: `r = mu_over_sigma * mu_over_sigma`; `z = sqrt(q)` when `q <= r`,
//!    else `z = (q + r) / (2 * mu_over_sigma)` (not finite: `Error::NoValue`); result
//!    `[sf(z), z]` (`z` is the equivalent one-sided significance).
//! 3. `cls_from_q`: `a = sqrt(q)`, `clsb = sf(a)`, `clb = normal_cdf(sqrt(q_asimov) - a)`;
//!    when `clb` is below `T::MIN_POSITIVE`: `Error::NoValue`; result `clsb / clb` (not
//!    finite: `Error::NoValue`).
//! 4. `expected_cls_limit`: `alpha = 1 - cl`, `p = alpha * normal_cdf(n_sigma)`; when `p` is
//!    below `T::MIN_POSITIVE` or not below 1: `Error::NoValue`; result
//!    `sigma * (z_from_p(p) + n_sigma)` (not finite: `Error::NoValue`).
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, `args` = the inputs in the
//! order of the signature (`c.arg(i)`); result vectors `[p, z]` or `[value]`.

use crate::error::{Error, check_finite, check_level, check_nonneg, check_positive, no_value};
use crate::float::Float;
use crate::normal::{normal_cdf, sf, z_from_p};

/// Turns a test statistic `q` into a p-value and a significance. You need it when your fit program
/// gives you `q`.
///
/// The half-chi-square p-value and significance `[p, z]` of `q0` or `q_mu`:
/// `z = sqrt(q)` and `p = 1 - Phi(z)`.
///
/// # Usage
///
/// Use this for a one-sided discovery or exclusion statistic in the large-sample
/// approximation. Pass the finite, nonnegative statistic `q`; the result contains
/// its p-value and equivalent one-sided Gaussian significance `[p, z]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`"q"`) when `q` is not finite or is negative.
/// A tail that underflows gives a p-value of zero.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::p_value_from_q;
/// let [p, z] = p_value_from_q(0.0_f64).unwrap();
/// assert_eq!(p.to_bits(), 0.5_f64.to_bits());
/// assert_eq!(z.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Take `q` from your fit program, or from [`crate::onoff_q`] for an on/off problem. For a limit
/// with a boundary at zero signal use [`p_value_q_tilde`]. The Gaussian tail is
/// [`crate::normal_sf`]. To read more, see [Wilks'
/// theorem](https://en.wikipedia.org/wiki/Wilks%27_theorem).
///
/// # See also
///
/// [`p_value_q_tilde`] for the boundary-adjusted statistic; [`cls_from_q`] for
/// asymptotic `CLs`.
///
/// # References
///
/// Method: `docs/methods/asymptotic.md#p_value_from_q`.
/// Source: Cowan et al. (2011): no locator yet; not read.
/// Status: a gap; its source or derivation is not complete.
pub fn p_value_from_q<T: Float>(q: T) -> Result<[T; 2], Error> {
    check_nonneg("q", q)?;
    let z = q.sqrt();
    Ok([sf(z), z])
}

/// Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it
/// when the signal must be positive.
///
/// The boundary-adjusted p-value and significance `[p, z]` of `q~_mu`.
/// With `m = mu_over_sigma`, `z = sqrt(q)` for `q <= m * m`, otherwise
/// `z = (q + m * m) / (2 * m)`; `p = 1 - Phi(z)`.
///
/// # Usage
///
/// Use this for a one-sided exclusion statistic with the physical boundary at zero.
/// Pass the finite, nonnegative `q` and the finite, positive tested signal divided
/// by its standard deviation, `mu_over_sigma`. The result is `[p, z]`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"q"` is not finite or is negative, or `"mu_over_sigma"`
/// is not finite or is not positive, checked in that order.
/// [`Error::NoValue`] when the computed significance is not finite.
/// A tail that underflows gives a p-value of zero.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::p_value_q_tilde;
/// let [_, z] = p_value_q_tilde(3.0_f64, 1.0).unwrap();
/// assert_eq!(z.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Use [`p_value_from_q`] when there is no boundary. For CLs from these statistics, use
/// [`cls_from_q`]. To read more, see [likelihood-ratio
/// test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).
///
/// # See also
///
/// [`p_value_from_q`] for the half-chi-square statistic; [`cls_from_q`] for
/// asymptotic `CLs`.
///
/// # References
///
/// Method: `docs/methods/asymptotic.md#p_value_q_tilde`.
/// Source: Cowan et al. (2011): no locator yet; not read.
/// Status: a gap; its source or derivation is not complete.
pub fn p_value_q_tilde<T: Float>(q: T, mu_over_sigma: T) -> Result<[T; 2], Error> {
    check_nonneg("q", q)?;
    check_positive("mu_over_sigma", mu_over_sigma)?;
    let r = mu_over_sigma * mu_over_sigma;
    let z = if q <= r {
        q.sqrt()
    } else {
        (q + r) / (T::TWO * mu_over_sigma)
    };
    if !z.is_finite() {
        return Err(no_value("the boundary-adjusted significance is not finite"));
    }
    Ok([sf(z), z])
}

/// Gives you CLs from the test statistic of your data and the test statistic of the Asimov data.
/// You need it to set a limit without trial experiments.
///
/// The asymptotic `CLs = (1 - Phi(sqrt(q))) / Phi(sqrt(q_asimov) - sqrt(q))`.
/// Both statistics must be finite and nonnegative.
///
/// # Usage
///
/// Use this to obtain an asymptotic `CLs` ratio from an observed exclusion statistic
/// `q` and its background-only Asimov value `q_asimov`. Both inputs are finite
/// and nonnegative; the result is a dimensionless ratio.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"q"` or `"q_asimov"` is not finite or is negative,
/// checked in that order. [`Error::NoValue`] when the denominator is below the
/// smallest positive normal value of the type, or the ratio is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::cls_from_q;
/// assert_eq!(cls_from_q(0.0_f64, 0.0).unwrap().to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// This is the large-sample counterpart of [`crate::cls_values`], which works from counts. Use
/// [`expected_cls_limit`] for the limit that you expect. To read more, see [CLs
/// method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)).
///
/// # See also
///
/// [`p_value_from_q`] for the p-value alone; [`expected_cls_limit`] for expected
/// upper limits.
///
/// # References
///
/// Method: `docs/methods/asymptotic.md#cls_from_q`.
/// Source: Cowan et al. (2011): no locator yet; not read.
/// Status: a gap; its source or derivation is not complete.
pub fn cls_from_q<T: Float>(q: T, q_asimov: T) -> Result<T, Error> {
    check_nonneg("q", q)?;
    check_nonneg("q_asimov", q_asimov)?;
    let a = q.sqrt();
    let numerator = sf(a);
    let denominator = normal_cdf(q_asimov.sqrt() - a)?;
    if denominator < T::MIN_POSITIVE {
        return Err(no_value(
            "the CLs denominator is below the smallest normal value",
        ));
    }
    let result = numerator / denominator;
    if !result.is_finite() {
        return Err(no_value("the CLs ratio is not finite"));
    }
    Ok(result)
}

/// Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate.
/// You need it to draw the expected band of a limit.
///
/// The expected `CLs` upper limit in the band `n_sigma`:
/// `sigma * (Phi^-1(1 - (1 - cl) * Phi(n_sigma)) + n_sigma)`.
/// `sigma` must be finite and positive, `cl` finite in `(0, 1)`, and `n_sigma` finite.
///
/// # Usage
///
/// Use this for expected upper limits in the large-sample approximation. Pass the
/// finite, positive signal standard deviation `sigma`, confidence level `cl` in
/// `(0, 1)`, and finite Gaussian band `n_sigma` (zero for the median). The result
/// has the units of `sigma`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"sigma"`, `"cl"`, or `"n_sigma"`, checked
/// in that order. [`Error::NoValue`] when the intermediate p-value is below the
/// smallest positive normal value or at least one, or the limit is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::expected_cls_limit;
/// use ricemath_phys_stats::normal::z_from_p;
/// let limit = expected_cls_limit(1.0_f64, 0.5, 0.0).unwrap();
/// assert!((limit - z_from_p(0.25_f64).unwrap()).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// This is the large-sample counterpart of [`crate::cls_expected_limits`], which works from counts.
/// For the observed ratio, use [`cls_from_q`]. The inverse normal tail is [`crate::z_from_p`]. To
/// read more, see [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)).
///
/// # See also
///
/// [`cls_from_q`] for the observed ratio; [`crate::cls::cls_expected_limits`] for
/// expected limits computed from Poisson counts.
///
/// # References
///
/// Method: `docs/methods/asymptotic.md#expected_cls_limit`.
/// Source: Cowan et al. (2011): no locator yet; not read.
/// Status: a gap; its source or derivation is not complete.
pub fn expected_cls_limit<T: Float>(sigma: T, cl: T, n_sigma: T) -> Result<T, Error> {
    check_positive("sigma", sigma)?;
    check_level("cl", cl)?;
    check_finite("n_sigma", n_sigma)?;
    let alpha = T::ONE - cl;
    let p = alpha * normal_cdf(n_sigma)?;
    if p < T::MIN_POSITIVE || p >= T::ONE {
        return Err(no_value(
            "the expected-limit p-value is outside the normal range",
        ));
    }
    let result = sigma * (z_from_p(p)? + n_sigma);
    if !result.is_finite() {
        return Err(no_value("the expected limit is not finite"));
    }
    Ok(result)
}
include!("asymptotic_u.rs");
