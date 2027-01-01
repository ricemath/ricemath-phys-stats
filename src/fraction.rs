//! Confidence intervals of a fraction: `k` successes in `n` trials.
//!
//! `k` and `n` are `u32`, `1 <= n <= MAX_COUNT`, `k <= n`. `cl` is a central confidence level,
//! above 0 and below 1, with no default; `alpha = 1 - cl`. Each interval is `[low, high]` with
//! `0 <= low <= high <= 1`. Inputs are checked in the order of the arguments.
//!
//! Sources: Cameron (2011), arXiv:1012.0566: the posterior `Beta(k + 1, n - k + 1)` of the
//! uniform prior (Eq. 2) and its quantiles at `alpha/2` and `1 - alpha/2` (Eq. 3; `read:
//! direct`); the Jeffreys prior `Beta(k + 1/2, n - k + 1/2)` (Section 3, `read: direct`); the
//! interval of Clopper and Pearson as stated there (Eq. 5 to 8, `read: direct`). The Wilson
//! interval is derived from the definition (the values `p` with
//! `(k/n - p)^2 = z^2 p (1-p) / n`; no paper is a source).
//!
//! The quantiles come from [`crate::beta_quantile`].

use crate::beta::quantile_unchecked;
use crate::error::{Error, check_count, check_level, check_positive, invalid};
use crate::float::Float;
use crate::normal::z_from_p;

/// The largest prior parameter: 1000000.
const MAX_PRIOR: u32 = 1_000_000;

fn check_fraction(k: u32, n: u32) -> Result<(), Error> {
    check_count("n", n)?;
    if n == 0 {
        return Err(invalid("n", "must be at least 1"));
    }
    if k > n {
        return Err(invalid("k", "must be at most n"));
    }
    Ok(())
}

fn check_prior<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_positive(name, v)?;
    if v > T::from_u32(MAX_PRIOR) {
        return Err(invalid(name, "must be at most 1e6"));
    }
    Ok(())
}

fn order<T: Float>(low: T, high: T) -> [T; 2] {
    let lo = low.max(T::ZERO).min(T::ONE);
    let hi = high.max(T::ZERO).min(T::ONE);
    if lo <= hi { [lo, hi] } else { [hi, hi] }
}

/// Gives you the equal-tailed Bayesian interval of a fraction `k / n`. You need it for an
/// efficiency or a proportion from a small count.
///
/// The interval is the pair of quantiles at `alpha/2` and `1 - alpha/2` of the posterior
/// `Beta(k + prior_a, n - k + prior_b)`. `prior_a = prior_b = 1` is the uniform prior (Cameron
/// 2011, Eq. 2 and 3); `prior_a = prior_b = 1/2` is the Jeffreys prior (Cameron 2011,
/// Section 3). The interval can exclude `k / n` when `k = 0` or `k = n`.
///
/// # Usage
///
/// `k` and `n` are counts (`1 <= n <= 1e6`, `k <= n`). `cl` is the central level in `(0, 1)`,
/// for example 0.683. The priors are dimensionless, above 0 and at most 1e6, with no default.
/// The result is `[low, high]`, dimensionless. For `k = 0` the interval does not contain
/// `k / n = 0`, and for `k = n` it does not contain 1: the posterior has no mass at the end.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT) or 0; `"k"` above `n`; `"cl"` not in
/// `(0, 1)`; `"prior_a"` or `"prior_b"` not finite, not above 0, or above 1e6.
/// [`Error::NoValue`] when a quantile is below the smallest normal number or
/// [`crate::beta_cdf`] gives no value.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::fraction_interval_bayes;
/// // 5 of 10 at the 1 sigma level, uniform prior: symmetric around 1/2 (Cameron 2011, Table 1).
/// let [lo, hi] = fraction_interval_bayes(5, 10, 0.683, 1.0_f64, 1.0).unwrap();
/// assert!((lo - 0.356).abs() < 6e-4 && (hi - 0.644).abs() < 6e-4);
/// ```
///
/// # How it fits
///
/// This function calls [`crate::beta_quantile`]. [`fraction_interval_exact`] is the classical
/// interval and contains this one. To read more, see
/// [binomial proportion confidence interval](https://en.wikipedia.org/wiki/Binomial_proportion_confidence_interval).
///
/// # See also
///
/// [`fraction_median_bayes`] gives the posterior median; [`fraction_interval_wilson`] is a
/// closed form.
///
/// # References
///
/// Method: `docs/methods/fraction.md#fraction_interval_bayes`.
/// Source: Cameron (2011): the place is in the register; read directly.
pub fn fraction_interval_bayes<T: Float>(
    k: u32,
    n: u32,
    cl: T,
    prior_a: T,
    prior_b: T,
) -> Result<[T; 2], Error> {
    check_fraction(k, n)?;
    check_level("cl", cl)?;
    check_prior("prior_a", prior_a)?;
    check_prior("prior_b", prior_b)?;
    let alpha = T::ONE - cl;
    let a = T::from_u32(k) + prior_a;
    let b = T::from_u32(n - k) + prior_b;
    let low = quantile_unchecked(alpha / T::TWO, a, b)?;
    let high = quantile_unchecked(T::ONE - alpha / T::TWO, a, b)?;
    Ok(order(low, high))
}

/// Gives you the median of the posterior of a fraction `k / n`. You need it as a point value
/// when `k = 0` or `k = n`, where `k / n` is at the edge.
///
/// The quantile at 1/2 of `Beta(k + prior_a, n - k + prior_b)` (the notes of Cameron 2011 on
/// `k = 0` and `k = n`, footnote of Section 3, `read: direct`).
///
/// # Usage
///
/// `k`, `n` and the priors are as in [`fraction_interval_bayes`]. The result is a dimensionless
/// number in `(0, 1]`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT) or 0; `"k"` above `n`; `"prior_a"` or
/// `"prior_b"` not finite, not above 0, or above 1e6. [`Error::NoValue`] as for
/// [`fraction_interval_bayes`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::fraction_median_bayes;
/// // The median of Beta(1, 2) is 1 - sqrt(1/2).
/// let m = fraction_median_bayes(0, 1, 1.0_f64, 1.0).unwrap();
/// assert!((m - 0.292_893_218_813_452_5).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// This function calls [`crate::beta_quantile`] at 1/2. To read more, see
/// [median](https://en.wikipedia.org/wiki/Median).
///
/// # See also
///
/// [`fraction_interval_bayes`] gives the interval of the same posterior.
///
/// # References
///
/// Method: `docs/methods/fraction.md#fraction_median_bayes`.
/// Source: Cameron (2011): the place is in the register; read directly.
pub fn fraction_median_bayes<T: Float>(k: u32, n: u32, prior_a: T, prior_b: T) -> Result<T, Error> {
    check_fraction(k, n)?;
    check_prior("prior_a", prior_a)?;
    check_prior("prior_b", prior_b)?;
    let a = T::from_u32(k) + prior_a;
    let b = T::from_u32(n - k) + prior_b;
    quantile_unchecked(T::HALF, a, b)
}

/// Gives you the interval of Clopper and Pearson for a fraction `k / n`: the classical interval
/// with a coverage of at least `cl`. You need it when the coverage must not fall below `cl`.
///
/// `low = beta_quantile(alpha/2, k, n-k+1)` and 0 for `k = 0`; `high = beta_quantile(1 - alpha/2,
/// k+1, n-k)` and 1 for `k = n`. For `k = n`, `low = (alpha/2)^(1/n)` (Cameron 2011, Eq. 7); for
/// `k = 0`, `high = 1 - (alpha/2)^(1/n)` (Eq. 8). The sums of Eq. 5 and 6 are the same
/// equations. `read: direct`.
///
/// # Usage
///
/// `k`, `n` and `cl` are as in [`fraction_interval_bayes`]. The result is `[low, high]`,
/// dimensionless, and contains the interval of [`fraction_interval_bayes`] with the uniform
/// prior.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT) or 0; `"k"` above `n`; `"cl"` not in
/// `(0, 1)`. [`Error::NoValue`] as for [`fraction_interval_bayes`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::fraction_interval_exact;
/// // 0 of 10: high = 1 - (alpha/2)^(1/10).
/// let [lo, hi] = fraction_interval_exact(0, 10, 0.9_f64).unwrap();
/// assert_eq!(lo, 0.0);
/// assert!((hi - 0.258_866_0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// This function calls [`crate::beta_quantile`]. [`fraction_interval_bayes`] is narrower.
/// To read more, see
/// [binomial proportion confidence interval](https://en.wikipedia.org/wiki/Binomial_proportion_confidence_interval).
///
/// # See also
///
/// [`fraction_interval_wilson`] is a closed form; [`crate::central_interval`] is the Poisson
/// counterpart.
///
/// # References
///
/// Method: `docs/methods/fraction.md#fraction_interval_exact`.
/// Source: Cameron (2011): the place is in the register; read directly.
pub fn fraction_interval_exact<T: Float>(k: u32, n: u32, cl: T) -> Result<[T; 2], Error> {
    check_fraction(k, n)?;
    check_level("cl", cl)?;
    let alpha = T::ONE - cl;
    let half = alpha / T::TWO;
    let xn = T::from_u32(n);
    let xk = T::from_u32(k);
    let low = if k == 0 {
        T::ZERO
    } else if k == n {
        (half.ln() / xn).exp()
    } else {
        quantile_unchecked(half, xk, xn - xk + T::ONE)?
    };
    let high = if k == n {
        T::ONE
    } else if k == 0 {
        -((half.ln() / xn).exp_m1())
    } else {
        quantile_unchecked(T::ONE - half, xk + T::ONE, xn - xk)?
    };
    Ok(order(low, high))
}

/// Gives you the Wilson score interval of a fraction `k / n`. You need it as a closed form
/// without iteration.
///
/// The values `p` with `(k/n - p)^2 = z^2 p (1-p) / n`, `z = z_from_p(alpha/2)`:
/// `high = (k + z^2/2 + z sqrt(k (n-k)/n + z^2/4)) / (n + z^2)` and
/// `low = k^2 / (n (n + z^2) high)`, the other root without a subtraction. `low` is exactly 0
/// for `k = 0`, and `high` is exactly 1 for `k = n`.
///
/// # Usage
///
/// `k`, `n` and `cl` are as in [`fraction_interval_bayes`]. The result is `[low, high]`,
/// dimensionless. For `k = 0`, `high = z^2 / (n + z^2)`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT) or 0; `"k"` above `n`; `"cl"` not in
/// `(0, 1)`. [`Error::NoValue`] when `z` is not available.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::fraction_interval_wilson;
/// let [lo, hi] = fraction_interval_wilson(0, 10, 0.95_f64).unwrap();
/// assert_eq!(lo, 0.0);
/// assert!((hi - 0.277_5).abs() < 1e-3);
/// ```
///
/// # How it fits
///
/// This function calls [`crate::z_from_p`]. [`fraction_interval_exact`] needs an iteration.
/// To read more, see
/// [binomial proportion confidence interval](https://en.wikipedia.org/wiki/Binomial_proportion_confidence_interval).
///
/// # See also
///
/// [`fraction_interval_exact`] and [`fraction_interval_bayes`] are the interval functions that
/// use the beta law.
///
/// # References
///
/// Method: `docs/methods/fraction.md#fraction_interval_wilson`.
/// The definition or the derivation is in the method section.
pub fn fraction_interval_wilson<T: Float>(k: u32, n: u32, cl: T) -> Result<[T; 2], Error> {
    check_fraction(k, n)?;
    check_level("cl", cl)?;
    let alpha = T::ONE - cl;
    let z = z_from_p(alpha / T::TWO)?;
    let z2 = z * z;
    let xn = T::from_u32(n);
    let xk = T::from_u32(k);
    let disc = (xk * (xn - xk)) / xn + z2 / T::from(4);
    let den = xn + z2;
    let high = if k == n {
        T::ONE
    } else {
        ((xk + z2 / T::TWO) + z * disc.sqrt()) / den
    };
    let low = if k == 0 {
        T::ZERO
    } else {
        (xk * xk) / ((xn * den) * high)
    };
    Ok(order(low, high))
}

#[rustfmt::skip]
#[path = "generated/fraction.rs"]
mod forms;
pub use forms::*;

/// The largest count that the functions of this module accept, for the doc tests.
pub use crate::uncertain_rest::{
    fraction_interval_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u,
    fraction_median_bayes_u,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_count_is_the_limit() {
        assert!(fraction_interval_exact(1, crate::MAX_COUNT + 1, 0.9_f64).is_err());
    }
}
