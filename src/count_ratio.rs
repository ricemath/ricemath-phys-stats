//! Limits for the ratio of two Poisson counts and for a hardness ratio.
//!
//! For two Poisson counts `a` and `b` with exposures `ea` and `eb`, the count `a`, given
//! `a + b`, is binomial with `p = r ea / (r ea + eb)`, where `r` is the ratio of the two rates
//! (`a / ea` over `b / eb`). Limits `[p_low, p_high]` for `p` (from the functions of
//! [`crate::fraction`]) give limits for `r = (p / (1 - p)) (eb / ea)`. The hardness ratio
//! `(Rh - Rs) / (Rh + Rs) = (r - 1) / (r + 1)` is a monotone function of `r`; for equal exposures
//! it is `2 p - 1`. The derivation is in `docs/expansion/count-ratio.md`.
//!
//! The background is not subtracted. For a source with background use the on/off functions.
//!
//! Sources: see `spec/count_ratio.yaml`. No text of the cited works was read for this row.

use crate::error::{Error, check_count, check_level, check_positive, invalid};
use crate::float::Float;
use crate::fraction::{fraction_interval_bayes, fraction_interval_exact, fraction_interval_wilson};

/// The method that gives the limits of the binomial fraction `a / (a + b)`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum RatioMethod<T> {
    /// The interval of Clopper and Pearson ([`fraction_interval_exact`]).
    Exact,
    /// The Wilson score interval ([`fraction_interval_wilson`]).
    Wilson,
    /// The equal-tailed Bayesian interval ([`fraction_interval_bayes`]) with the prior
    /// `Beta(prior_a, prior_b)`.
    Bayes {
        /// The first prior parameter, above 0 and at most 1e6.
        prior_a: T,
        /// The second prior parameter, above 0 and at most 1e6.
        prior_b: T,
    },
}

fn fraction_limits<T: Float>(
    a: u32,
    b: u32,
    cl: T,
    method: RatioMethod<T>,
) -> Result<[T; 2], Error> {
    check_count("a", a)?;
    check_count("b", b)?;
    if a == 0 && b == 0 {
        return Err(invalid("a", "a and b must not both be 0"));
    }
    check_level("cl", cl)?;
    let n = a
        .checked_add(b)
        .ok_or_else(|| invalid("b", "a + b is too large"))?;
    match method {
        RatioMethod::Exact => fraction_interval_exact(a, n, cl),
        RatioMethod::Wilson => fraction_interval_wilson(a, n, cl),
        RatioMethod::Bayes { prior_a, prior_b } => {
            fraction_interval_bayes(a, n, cl, prior_a, prior_b)
        }
    }
}

/// Ratio from a fraction limit; `None` when the fraction is 1 (no upper limit).
fn ratio_of<T: Float>(p: T, scale: T) -> Option<T> {
    if p >= T::ONE {
        None
    } else {
        Some(p / (T::ONE - p) * scale)
    }
}

/// Gives you limits for the ratio of the rates of two Poisson counts. You need it for small
/// counts, where the usual error formula of a ratio is wrong.
///
/// `a` and `b` are counts with exposures `exposure_a` and `exposure_b`. The result is
/// `(low, high)` for `r = (a / exposure_a) / (b / exposure_b)`. `high` is `None` when the
/// upper limit does not exist (`b = 0` with the methods Exact and Wilson). `low` is 0 for
/// `a = 0`. The background is not subtracted; for a source with background use
/// [`crate::onoff_profile_b`] and the on/off functions.
///
/// # Usage
///
/// `a` and `b` are counts with `a + b` from 1 to 1e6. The exposures are above 0 and finite
/// (any one unit). `cl` is the central level in `(0, 1)`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"a"` or `"b"` above [`MAX_COUNT`](crate::MAX_COUNT) or both 0;
/// `"exposure_a"` or `"exposure_b"` not finite or not above 0; `"cl"` not in `(0, 1)`; a prior
/// out of range. [`Error::NoValue`] as for [`fraction_interval_exact`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::{count_ratio_interval, RatioMethod};
/// let (lo, hi) = count_ratio_interval(5, 0, 1.0_f64, 1.0, 0.9, RatioMethod::Exact).unwrap();
/// assert!(lo > 0.0 && hi.is_none());
/// ```
///
/// # How it fits
///
/// This function calls [`fraction_interval_exact`], [`fraction_interval_wilson`] or
/// [`fraction_interval_bayes`]. [`hardness_ratio_interval`] maps the limits to `[-1, 1]`.
///
/// # See also
///
/// [`hardness_ratio_interval`].
pub fn count_ratio_interval<T: Float>(
    a: u32,
    b: u32,
    exposure_a: T,
    exposure_b: T,
    cl: T,
    method: RatioMethod<T>,
) -> Result<(T, Option<T>), Error> {
    check_positive("exposure_a", exposure_a)?;
    check_positive("exposure_b", exposure_b)?;
    let [p_low, p_high] = fraction_limits(a, b, cl, method)?;
    let scale = exposure_b / exposure_a;
    if !(scale.is_finite() && scale > T::ZERO) {
        return Err(invalid("exposure_b", "ratio of the exposures out of range"));
    }
    let low = ratio_of(p_low, scale).unwrap_or(T::ZERO);
    let high = ratio_of(p_high, scale);
    if !low.is_finite() || high.is_some_and(|h| !h.is_finite()) {
        return Err(invalid("exposure_b", "ratio of the exposures out of range"));
    }
    Ok((low, high))
}

/// Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of the rates of a hard and
/// a soft count. You need it for the colour of an X-ray source with few counts.
///
/// The limits of the rate ratio `r = Rh / Rs` (see [`count_ratio_interval`]) map to
/// `(r - 1) / (r + 1)`. An upper limit of `r` that does not exist gives the upper limit 1. The
/// background is not subtracted.
///
/// # Usage
///
/// The inputs are as in [`count_ratio_interval`] (`hard` is `a`, `soft` is `b`). The result is
/// `[low, high]` inside `[-1, 1]`.
///
/// # Errors
///
/// As [`count_ratio_interval`], with `"exposure_hard"` and `"exposure_soft"` for the exposures.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::{hardness_ratio_interval, RatioMethod};
/// let [lo, hi] = hardness_ratio_interval(5, 2, 1.0_f64, 1.0, 0.9, RatioMethod::Exact).unwrap();
/// assert!(-1.0 <= lo && lo < hi && hi <= 1.0);
/// ```
///
/// # How it fits
///
/// This function calls [`count_ratio_interval`].
///
/// # See also
///
/// [`count_ratio_interval`].
pub fn hardness_ratio_interval<T: Float>(
    hard: u32,
    soft: u32,
    exposure_hard: T,
    exposure_soft: T,
    cl: T,
    method: RatioMethod<T>,
) -> Result<[T; 2], Error> {
    check_positive("exposure_hard", exposure_hard)?;
    check_positive("exposure_soft", exposure_soft)?;
    let (low, high) = count_ratio_interval(hard, soft, exposure_hard, exposure_soft, cl, method)?;
    let map = |r: T| (r - T::ONE) / (r + T::ONE);
    let hi = high.map_or(T::ONE, map);
    Ok([map(low).max(-T::ONE), hi.min(T::ONE)])
}

#[rustfmt::skip]
#[path = "generated/count_ratio.rs"]
mod forms;
pub use forms::*;

include!("count_ratio_u.rs");
