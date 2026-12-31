//! Poisson probabilities with stable forms: the probability of `n` events, the distribution
//! function `P(N <= n)` and the survival function `P(N >= n)` for the mean `mu`.
//!
//! Design point P6 (`PLAN.md`). The probability is the saddle-point form
//! `p(n; mu) = exp(-(stirlerr(n) + bd0(n, mu))) / sqrt(2 pi n)`: the exponent has no
//! cancellation, so the relative error stays near the rounding of one `exp` also for
//! `n = 10^6` (the textbook form `exp(n ln mu - mu - ln n!)` loses about `|n ln mu| eps`).
//! The sums run from their largest term into the tail, so each tail keeps its relative
//! accuracy, and the other side is `1 - tail`.
//!
//! Method (the fixtures were measured with this operation order):
//!
//! 1. `stirlerr(n) = ln n! - (n + 1/2) ln n + n - ln sqrt(2 pi)`: for `n <= 15`
//!    `((ln_gamma(x + 1) - (x + 0.5) ln x) + x) - 0.5 ln(TAU)`; for `n > 15` the Stirling
//!    series `(S0 - (S1 - (S2 - (S3 - S4 / x2) / x2) / x2) / x2) / x`, `x2 = x * x`,
//!    `S0 = 1/12`, `S1 = 1/360`, `S2 = 1/1260`, `S3 = 1/1680`, `S4 = 1/1188` (each `1 / T::from(k)`).
//! 2. `bd0(x, mu) = x ln(x / mu) + mu - x`: when `|x - mu| < 0.1 (x + mu)`, with
//!    `d = x - mu`, `v = d / (x + mu)`: `s = d * v`, `ej = 2 x v` (`(TWO * x) * v`),
//!    `v2 = v * v`, then for `j = 1, 2, ...`: `ej = ej * v2`, `t = ej / (2 j + 1)`,
//!    `s = s + t`, stop after the step where `|t| <= |s| eps` (at most 1000 steps); else
//!    `(x * ln(x / mu) + mu) - x`.
//! 3. `poisson_pmf`: `mu = 0` gives `1` for `n = 0` and `0` else; `n = 0` gives `exp(-mu)`;
//!    else `exp(-(stirlerr(n) + bd0(x, mu))) / sqrt(TAU * x)` with `x = T::from_u32(n)`.
//! 4. `lower(n, mu)` (sum of `p(k)` for `k = n, n - 1, ..., 0`): `t = p(n)`, `s = t`; for
//!    `k = n` down to 1: `t = (t * k) / mu`, `s = s + t`, stop after the step where
//!    `t <= s eps`. `upper(m, mu)` (sum for `k = m, m + 1, ...`): `t = p(m)`, `s = t`; for
//!    `k = m + 1, m + 2, ...`: `t = (t * mu) / k`, `s = s + t`, stop after the step where
//!    `t <= s eps`.
//! 5. `poisson_cdf(n, mu)`: `mu = 0` gives 1; `x < mu` gives `lower(n, mu)`, else
//!    `1 - upper(n + 1, mu)`. `poisson_sf(n, mu)`: `n = 0` gives 1; `mu = 0` gives 0;
//!    `x > mu` gives `upper(n, mu)`, else `1 - lower(n - 1, mu)`.

use crate::error::{Error, check_count, check_mean};
use crate::float::Float;
use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError};

/// Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to
/// judge a count against a known average.
///
/// The Poisson probability `P(N = n) = mu^n exp(-mu) / n!` of `n` events for the mean `mu`.
///
/// # Usage
///
/// Use for the probability of exactly `n` events; use [`poisson_cdf`] or
/// [`poisson_sf`] for a cumulative probability.
/// `n` is a dimensionless event count in `0..=1_000_000`; `mu` is a finite expected
/// count in `0..=10_000_000`, not a rate per unit time.
/// At `mu = 0`, only `n = 0` has nonzero probability.
/// Results below the type's smallest value become 0; use `f64` for smaller probabilities.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT); `"mu"` not finite,
/// below 0 or above [`MAX_MEAN`](crate::MAX_MEAN). A probability below the smallest value of
/// the type is 0 (no error).
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::poisson_pmf;
/// assert_eq!(poisson_pmf(0, 0.0_f64), Ok(1.0));
/// let p = poisson_pmf(3, 2.0_f64).unwrap(); // 8 exp(-2) / 6
/// assert!((p - 0.180_447_044_315_483_6).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// Use [`poisson_cdf`] for `n` events or fewer and [`poisson_sf`] for `n` events or more. The other
/// Poisson functions of this library build on the same probabilities, for example
/// [`crate::upper_limit`] and [`crate::cls_values`]. To read more, see [Poisson
/// distribution](https://en.wikipedia.org/wiki/Poisson_distribution).
///
/// # See also
///
/// [`poisson_cdf`] sums through `n`; [`poisson_sf`] sums from `n` upward.
///
/// # References
///
/// Method: `docs/methods/poisson.md#poisson_pmf`.
/// Source: Loader (2000): no locator yet; not read.
pub fn poisson_pmf<T: Float>(n: u32, mu: T) -> Result<T, Error> {
    check_count("n", n)?;
    check_mean("mu", mu)?;
    Ok(pmf(n, mu))
}

/// Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to
/// judge a count against a known average.
///
/// The Poisson distribution function `P(N <= n)` for the mean `mu`.
///
/// # Usage
///
/// Use for the probability of at most `n` events; use [`poisson_sf`] directly
/// for a small upper-tail probability, or [`poisson_pmf`] for exactly `n`.
/// `n` is a dimensionless event count in `0..=1_000_000`; `mu` is a finite expected
/// count in `0..=10_000_000`, not a rate per unit time.
/// The endpoint `n` is included; at `mu = 0` the result is 1.
/// Results below the type's smallest value become 0; use `f64` for smaller probabilities.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT); `"mu"` not finite,
/// below 0 or above [`MAX_MEAN`](crate::MAX_MEAN). Underflow gives 0, not an error.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::poisson_cdf;
/// let p = poisson_cdf(2, 3.0_f64).unwrap(); // 8.5 exp(-3)
/// assert!((p - 0.423_190_081_126_843_5).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`poisson_pmf`] for exactly `n` events and [`poisson_sf`] for the upper tail.
/// [`crate::cls_values`] uses this lower tail to build CLs. To read more, see [Cumulative
/// distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function).
///
/// # See also
///
/// [`poisson_pmf`] gives exactly `n`; [`poisson_sf`] gives at least `n`.
///
/// # References
///
/// Method: `docs/methods/poisson.md#poisson_cdf`.
/// Source: Loader (2000): no locator yet; not read.
pub fn poisson_cdf<T: Float>(n: u32, mu: T) -> Result<T, Error> {
    check_count("n", n)?;
    check_mean("mu", mu)?;
    Ok(cdf(n, mu))
}

/// Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to
/// judge a count against a known average.
///
/// The Poisson survival function `P(N >= n)` for the mean `mu` (note: `>=`, so it is the
/// p-value of an observed count `n`).
///
/// # Usage
///
/// Use for the probability of at least the observed `n` events; use
/// [`poisson_cdf`] for at most `n`, or [`poisson_pmf`] for exactly `n`.
/// `n` is a dimensionless event count in `0..=1_000_000`; `mu` is a finite expected
/// count in `0..=10_000_000`, not a rate per unit time.
/// This tail includes `n`: it is not `1 - poisson_cdf(n, mu)`.
/// At `n = 0` the result is 1; at `mu = 0` and positive `n` it is 0.
/// Results below the type's smallest value become 0; use `f64` for smaller probabilities.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT); `"mu"` not finite,
/// below 0 or above [`MAX_MEAN`](crate::MAX_MEAN). Underflow gives 0, not an error.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::poisson_sf;
/// assert_eq!(poisson_sf(0, 5.0_f32), Ok(1.0));
/// let p = poisson_sf(1, 1e-9_f64).unwrap(); // 1 - exp(-1e-9)
/// assert!((p - 9.999_999_995e-10).abs() < 1e-23);
/// ```
///
/// # How it fits
///
/// This is the p-value of a count. Use [`crate::z_from_p`] to turn it into a significance, or call
/// [`crate::discovery_p_value`], which does both. Use [`poisson_cdf`] for `n` events or fewer. To
/// read more, see [survival function](https://en.wikipedia.org/wiki/Survival_function).
///
/// # See also
///
/// [`poisson_pmf`] gives exactly `n`; [`poisson_cdf`] gives at most `n`.
///
/// # References
///
/// Method: `docs/methods/poisson.md#poisson_sf`.
/// Source: Loader (2000): no locator yet; not read.
pub fn poisson_sf<T: Float>(n: u32, mu: T) -> Result<T, Error> {
    check_count("n", n)?;
    check_mean("mu", mu)?;
    Ok(sf(n, mu))
}

/// `P(N <= n)` without the input checks (crate-internal; `n <= MAX_COUNT`, `mu` checked).
pub(crate) fn cdf<T: Float>(n: u32, mu: T) -> T {
    if mu <= T::ZERO {
        return T::ONE;
    }
    if T::from_u32(n) < mu {
        lower(n, mu)
    } else {
        T::ONE - upper(n + 1, mu)
    }
}

/// `P(N >= n)` without the input checks (crate-internal; `n <= MAX_COUNT`, `mu` checked).
pub(crate) fn sf<T: Float>(n: u32, mu: T) -> T {
    let Some(below) = n.checked_sub(1) else {
        return T::ONE;
    };
    if mu <= T::ZERO {
        return T::ZERO;
    }
    if T::from_u32(n) > mu {
        upper(n, mu)
    } else {
        T::ONE - lower(below, mu)
    }
}

/// `P(N = n)` without the input checks (crate-internal; `n <= MAX_COUNT + 1`, `mu` checked).
pub(crate) fn pmf<T: Float>(n: u32, mu: T) -> T {
    if mu <= T::ZERO {
        return if n == 0 { T::ONE } else { T::ZERO };
    }
    if n == 0 {
        return (-mu).exp();
    }
    let x = T::from_u32(n);
    (-(stirlerr::<T>(n) + bd0(x, mu))).exp() / (T::TAU * x).sqrt()
}

/// `ln n! - (n + 1/2) ln n + n - ln sqrt(2 pi)` for `n >= 1`.
fn stirlerr<T: Float>(n: u32) -> T {
    let x = T::from_u32(n);
    if n <= 15 {
        let ls = T::HALF * T::TAU.ln();
        return (((x + T::ONE).ln_gamma() - (x + T::HALF) * x.ln()) + x) - ls;
    }
    let s0 = T::ONE / T::from(12);
    let s1 = T::ONE / T::from(360);
    let s2 = T::ONE / T::from(1260);
    let s3 = T::ONE / T::from(1680);
    let s4 = T::ONE / T::from(1188);
    let x2 = x * x;
    (s0 - (s1 - (s2 - (s3 - s4 / x2) / x2) / x2) / x2) / x
}

/// `x ln(x / mu) + mu - x` for `x > 0`, `mu > 0`, without cancellation near `x = mu`.
fn bd0<T: Float>(x: T, mu: T) -> T {
    let d = x - mu;
    let sum = x + mu;
    if d.abs() < sum / T::from(10) {
        let v = d / sum;
        let mut s = d * v;
        let mut ej = (T::TWO * x) * v;
        let v2 = v * v;
        for j in 1..=1000_u16 {
            ej = ej * v2;
            let t = ej / T::from(2 * j + 1);
            s = s + t;
            if t.abs() <= s.abs() * T::EPSILON {
                break;
            }
        }
        s
    } else {
        (x * (x / mu).ln() + mu) - x
    }
}

/// The sum of `P(N = k)` for `k = n, n - 1, ..., 0`, from the largest term down (`n < mu`).
fn lower<T: Float>(n: u32, mu: T) -> T {
    let mut t = pmf(n, mu);
    let mut s = t;
    let mut k = n;
    while k > 0 {
        t = (t * T::from_u32(k)) / mu;
        s = s + t;
        if t <= s * T::EPSILON {
            break;
        }
        k -= 1;
    }
    s
}

/// The sum of `P(N = k)` for `k = m, m + 1, ...`, from the largest term up (`m > mu`).
fn upper<T: Float>(m: u32, mu: T) -> T {
    let mut t = pmf(m, mu);
    let mut s = t;
    let mut k = m;
    while k < u32::MAX {
        k += 1;
        t = (t * mu) / T::from_u32(k);
        s = s + t;
        if t <= s * T::EPSILON {
            break;
        }
    }
    s
}

/// The result of a `_propagate` call with the one input `mu` (crate-internal).
fn mu_result<T: Float>(
    v: T,
    g: [f64; 1],
    std_dev: &[T; 1],
    correlation: Option<&[[T; 1]; 1]>,
    m: f64,
) -> Result<Propagated<T, 1>, UncertainError> {
    let (u, r) = uncertain::inputs(std_dev, &["mu"], correlation)?;
    let sd = u.first().copied().unwrap_or(0.0);
    let top = f64::from(crate::error::MAX_MEAN) * (1.0 + f64::EPSILON);
    let warning = uncertain::near_limit("mu", m, sd, 0.0, top);
    uncertain::finish(v, g, &u, r.as_ref(), warning, "the slope is not finite")
}

/// The uncertain form of [`poisson_pmf`]: `mu` is a [`Measured`], `n` stays a plain count.
///
/// The slope with respect to `mu` is `P(n-1) - P(n)`. The value has the bits of the plain call.
///
/// # Usage
///
/// Give `mu` as a [`Measured`] (expected count). The standard deviation is `|slope|` times that
/// of `mu`. When `mu` +/- 2 standard deviations leaves `[0, 1e7]` the result has the
/// `near_limit` warning for `mu`. The function has no seam and no point without a slope.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::poisson::{poisson_pmf, poisson_pmf_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = poisson_pmf_u(3, Measured::new(2.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), poisson_pmf(3, 2.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`poisson_pmf_propagate`] gives the gradient too.
///
/// # See also
///
/// [`poisson_cdf_u`] for a neighbouring form.
///
/// # References
///
/// Same method as `poisson_pmf`; see its entry.
pub fn poisson_pmf_u<T: Float>(n: u32, mu: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    poisson_pmf_propagate(n, [mu.value()], [mu.std_dev()], None).map(|p| p.output)
}

/// The lower-level form of [`poisson_pmf_u`]: arrays of value and standard deviation, an optional
/// correlation matrix and the full gradient.
///
/// # Usage
///
/// The gradient holds the slope `P(n-1) - P(n)`, also when `mu` is exact.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`]
/// and [`UncertainError::Unavailable`] as for [`poisson_pmf_u`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::poisson::poisson_pmf_propagate;
/// let p = poisson_pmf_propagate(3, [2.0_f64], [0.0], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # How it fits
///
/// [`poisson_pmf_u`] calls this function.
///
/// # See also
///
/// [`poisson_cdf_u`] for a neighbouring form.
///
/// # References
///
/// Same method as `poisson_pmf`; see its entry.
pub fn poisson_pmf_propagate<T: Float>(
    n: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [mu] = value;
    let v = poisson_pmf(n, mu)?;
    let m = mu.to_f64();
    let g = [n.checked_sub(1).map_or(0.0, |k| pmf(k, m)) - pmf(n, m)];
    mu_result(v, g, &std_dev, correlation, m)
}

/// The uncertain form of [`poisson_cdf`]: `mu` is a [`Measured`], `n` stays a plain count.
///
/// The slope with respect to `mu` is `-P(n)`. The value has the bits of the plain call.
///
/// # Usage
///
/// Give `mu` as a [`Measured`] (expected count). The standard deviation is `|slope|` times that
/// of `mu`. When `mu` +/- 2 standard deviations leaves `[0, 1e7]` the result has the
/// `near_limit` warning for `mu`. The function has no seam and no point without a slope.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::poisson::{poisson_cdf, poisson_cdf_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = poisson_cdf_u(2, Measured::new(2.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), poisson_cdf(2, 2.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`poisson_cdf_propagate`] gives the gradient too.
///
/// # See also
///
/// [`poisson_sf_u`] for a neighbouring form.
///
/// # References
///
/// Same method as `poisson_cdf`; see its entry.
pub fn poisson_cdf_u<T: Float>(n: u32, mu: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    poisson_cdf_propagate(n, [mu.value()], [mu.std_dev()], None).map(|p| p.output)
}

/// The lower-level form of [`poisson_cdf_u`]: arrays of value and standard deviation, an optional
/// correlation matrix and the full gradient.
///
/// # Usage
///
/// The gradient holds the slope `-P(n)`, also when `mu` is exact.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`]
/// and [`UncertainError::Unavailable`] as for [`poisson_cdf_u`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::poisson::poisson_cdf_propagate;
/// let p = poisson_cdf_propagate(2, [2.0_f64], [0.0], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # How it fits
///
/// [`poisson_cdf_u`] calls this function.
///
/// # See also
///
/// [`poisson_sf_u`] for a neighbouring form.
///
/// # References
///
/// Same method as `poisson_cdf`; see its entry.
pub fn poisson_cdf_propagate<T: Float>(
    n: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [mu] = value;
    let v = poisson_cdf(n, mu)?;
    let m = mu.to_f64();
    let g = [-pmf(n, m)];
    mu_result(v, g, &std_dev, correlation, m)
}

/// The uncertain form of [`poisson_sf`]: `mu` is a [`Measured`], `n` stays a plain count.
///
/// The slope with respect to `mu` is `+P(n-1)` (0 for `n = 0`). The value has the bits of the plain call.
///
/// # Usage
///
/// Give `mu` as a [`Measured`] (expected count). The standard deviation is `|slope|` times that
/// of `mu`. When `mu` +/- 2 standard deviations leaves `[0, 1e7]` the result has the
/// `near_limit` warning for `mu`. The function has no seam and no point without a slope.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::poisson::{poisson_sf, poisson_sf_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = poisson_sf_u(2, Measured::new(2.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), poisson_sf(2, 2.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`poisson_sf_propagate`] gives the gradient too.
///
/// # See also
///
/// [`poisson_cdf_u`] for a neighbouring form.
///
/// # References
///
/// Same method as `poisson_sf`; see its entry.
pub fn poisson_sf_u<T: Float>(n: u32, mu: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    poisson_sf_propagate(n, [mu.value()], [mu.std_dev()], None).map(|p| p.output)
}

/// The lower-level form of [`poisson_sf_u`]: arrays of value and standard deviation, an optional
/// correlation matrix and the full gradient.
///
/// # Usage
///
/// The gradient holds the slope `+P(n-1)` (0 for `n = 0`), also when `mu` is exact.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`]
/// and [`UncertainError::Unavailable`] as for [`poisson_sf_u`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::poisson::poisson_sf_propagate;
/// let p = poisson_sf_propagate(2, [2.0_f64], [0.0], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # How it fits
///
/// [`poisson_sf_u`] calls this function.
///
/// # See also
///
/// [`poisson_cdf_u`] for a neighbouring form.
///
/// # References
///
/// Same method as `poisson_sf`; see its entry.
pub fn poisson_sf_propagate<T: Float>(
    n: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [mu] = value;
    let v = poisson_sf(n, mu)?;
    let m = mu.to_f64();
    let g = [n.checked_sub(1).map_or(0.0, |k| pmf(k, m))];
    mu_result(v, g, &std_dev, correlation, m)
}

#[rustfmt::skip]
#[path = "generated/poisson.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{poisson_cdf, poisson_pmf, poisson_sf};
    use crate::{Error, Float};

    #[test]
    fn bd0_at_the_series_boundary_has_the_correct_rounded_bits() {
        // Independent rational enclosure: ln(11/9) = 2 sum 1/((2j+1)10^(2j+1)).
        // Each integer division loses less than one unit of 2^-100, and the tail
        // after sixteen terms is less than one such unit.
        let scale = 1_u128 << 100;
        let mut log_lower = 0_u128;
        for j in 0..16_u32 {
            let odd = 2 * j + 1;
            log_lower += (2 * scale) / (u128::from(odd) * 10_u128.pow(odd));
        }
        let lower = 290 * scale - 1305 * (log_lower + 17);
        let upper = 290 * scale - 1305 * log_lower;
        // The value is in [16, 32), whose binary64 spacing is 2^-48.
        let round = |v: u128| u64::try_from((v + (1_u128 << 51)) >> 52).unwrap();
        assert_eq!(round(lower), round(upper));
        let bits = (1027_u64 << 52) + round(lower) - (1_u64 << 52);
        assert_eq!(super::bd0(1305.0_f64, 1595.0).to_bits(), bits);
    }

    #[test]
    fn lower_sum_from_zero_has_one_term() {
        // P(N <= 0; 0) = 1. The sum starts at k = 0, so it must not step further
        // down: a step would form 0/0. The public functions answer mu = 0 before
        // they call the helper, so only a direct call reaches this boundary.
        assert_eq!(super::lower(0, 0.0_f64).to_bits(), 1.0_f64.to_bits());
        assert_eq!(super::lower(0, 0.0_f32).to_bits(), 1.0_f32.to_bits());
    }

    #[test]
    fn upper_sum_stops_at_the_largest_count() {
        // There is no count above u32::MAX: the sum is its first term, and that
        // term, exp(-1) / u32::MAX!, rounds to 0.
        assert_eq!(super::upper(u32::MAX, 1.0_f64).to_bits(), 0);
        assert_eq!(super::upper(u32::MAX, 1.0_f32).to_bits(), 0);
    }

    fn close<T: Float>(a: T, b: f64, rel: f64) -> bool {
        Float::abs(a.to_f64() - b) <= rel * Float::abs(b)
    }

    #[test]
    fn small_cases_by_hand() {
        // P(N = k; 2) = 2^k exp(-2) / k!
        let e2 = Float::exp(-2.0_f64);
        let mut f = 1.0;
        let mut cum = 0.0;
        for k in 0_u32..30 {
            if k > 0 {
                f *= 2.0 / f64::from(k);
            }
            let p = f * e2;
            cum += p;
            assert!(close(poisson_pmf(k, 2.0_f64).unwrap(), p, 1e-13), "{k}");
            assert!(close(poisson_cdf(k, 2.0_f64).unwrap(), cum, 1e-14), "{k}");
            if k < 6 {
                assert!(
                    close(poisson_sf(k + 1, 2.0_f64).unwrap(), 1.0 - cum, 1e-13),
                    "{k}"
                );
            }
        }
    }

    #[test]
    fn edges_and_inputs() {
        assert_eq!(poisson_pmf(3, 0.0_f64), Ok(0.0));
        assert_eq!(poisson_cdf(0, 0.0_f32), Ok(1.0));
        assert_eq!(poisson_sf(2, 0.0_f64), Ok(0.0));
        assert_eq!(poisson_sf(0, 3.0_f64), Ok(1.0));
        assert!(matches!(
            poisson_pmf(1_000_001, 1.0_f64),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            poisson_cdf(1, -1.0_f32),
            Err(Error::InvalidInput { name: "mu", .. })
        ));
        assert!(matches!(
            poisson_sf(1, f64::NAN),
            Err(Error::InvalidInput { name: "mu", .. })
        ));
    }
}
