//! The Cash statistic, the C statistic and the W statistic for binned Poisson data.
//!
//! All four are derived from the Poisson likelihood; no paper is a source (method names: Cash
//! statistic, C statistic, W statistic, `read: none`, `locator: missing`).
//!
//! `counts` is a slice of `u32` (each at most [`MAX_COUNT`](crate::MAX_COUNT)), `model` a slice of expected counts
//! (each from 0 to [`MAX_MEAN`](crate::MAX_MEAN)); both have the same length, at least 1. A bin with `n = 0`
//! adds `2 m`. A bin with `m = 0` and `n > 0` gives [`Error::NoValue`].
//!
//! * `cash`: `C = 2 sum_i (m_i - n_i ln m_i)`, which is -2 ln of the Poisson likelihood
//!   without the terms that depend on the data only.
//! * `cstat`: `2 sum_i (m_i - n_i + n_i ln(n_i / m_i))`, each bin `2 m h(n/m - 1)` with
//!   `h(x) = (1 + x) ln(1 + x) - x`.
//! * `cstat_expected`: the mean and the variance of `cstat` when the counts follow the model.
//! * `wstat`: the sum of [`crate::onoff_q`] over the bins.

use crate::error::{Error, check_count, check_mean, check_positive, invalid, no_value};
use crate::float::Float;
use crate::onoff::onoff_q;
use crate::poisson::pmf;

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

fn check_lengths<T>(counts: &[u32], model: &[T]) -> Result<(), Error> {
    if counts.is_empty() {
        return Err(invalid("counts", "must have at least 1 element"));
    }
    if counts.len() != model.len() {
        return Err(invalid("model", "must have the length of counts"));
    }
    Ok(())
}

fn finite<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not finite"))
    }
}

/// `2 m h(n / m - 1)`, the term of one bin of `cstat`; `m >= 0`.
fn cstat_term<T: Float>(n: u32, m: T) -> Result<T, Error> {
    if n == 0 {
        return Ok(T::TWO * m);
    }
    if m <= T::ZERO {
        return Err(no_value("the model is 0 in a bin with a positive count"));
    }
    Ok(T::TWO * (m * h((T::from_u32(n) - m) / m)))
}

/// Gives you the Cash statistic of binned counts against a model. You need it to fit a model
/// to Poisson counts.
///
/// `C = 2 sum_i (m_i - n_i ln m_i)`: -2 ln of the Poisson likelihood without the terms that
/// depend on the data only.
///
/// # Usage
///
/// `counts` are event counts (each at most 1e6); `model` are expected counts per bin (each in
/// `[0, 1e7]`), of equal length, at least 1. The result is dimensionless. A bin with a zero
/// count adds `2 m`. Differences of `C` between models are meaningful; its size is not.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"counts"` empty or a count above [`MAX_COUNT`](crate::MAX_COUNT); `"model"` of
/// another length, not finite, below 0, or above [`MAX_MEAN`](crate::MAX_MEAN). [`Error::NoValue`] when a bin
/// has a model of 0 and a positive count, or the sum is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cash;
/// // One bin, n = 0: 2 m.
/// assert_eq!(cash(&[0], &[1.5_f64]), Ok(3.0));
/// let c = cash(&[3, 5], &[2.0_f64, 4.0]).unwrap();
/// assert!((c - 2.0 * (2.0 - 3.0 * 2.0_f64.ln() + 4.0 - 5.0 * 4.0_f64.ln())).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`cstat`] subtracts the saturated model; [`wstat`] adds an unmodelled background. To read
/// more, see [likelihood function](https://en.wikipedia.org/wiki/Likelihood_function).
///
/// # See also
///
/// [`cstat`] is non-negative and has a known mean; [`wstat`] handles an off region.
///
/// # References
///
/// Method: `docs/methods/cash.md#cash`.
/// The definition or the derivation is in the method section.
pub fn cash<T: Float>(counts: &[u32], model: &[T]) -> Result<T, Error> {
    check_lengths(counts, model)?;
    let mut sum = T::ZERO;
    for (&n, &m) in counts.iter().zip(model.iter()) {
        check_count("counts", n)?;
        check_mean("model", m)?;
        if n == 0 {
            sum = sum + m;
        } else if m <= T::ZERO {
            return Err(no_value("the model is 0 in a bin with a positive count"));
        } else {
            sum = sum + (m - T::from_u32(n) * m.ln());
        }
    }
    finite(T::TWO * sum)
}

/// Gives you the C statistic: the Poisson likelihood against the model that equals the data.
/// You need it as a goodness-of-fit value that is 0 or more.
///
/// `2 sum_i (m_i - n_i + n_i ln(n_i / m_i))`, each bin with `m > 0` computed as
/// `2 m h(n/m - 1)`, `h(x) = (1 + x) ln(1 + x) - x`.
///
/// # Usage
///
/// Inputs as for [`cash`]. The result is dimensionless and at least 0. For large counts it
/// follows a chi-square law with one degree of freedom per bin approximately; see
/// [`cstat_expected`] for the exact mean and variance.
///
/// # Errors
///
/// As for [`cash`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cstat;
/// assert_eq!(cstat(&[4], &[4.0_f64]), Ok(0.0));
/// assert_eq!(cstat(&[0], &[2.5_f64]), Ok(5.0));
/// ```
///
/// # How it fits
///
/// `cstat - cash` equals `2 sum (n ln n - n)`, which does not depend on the model. To read more,
/// see [deviance](https://en.wikipedia.org/wiki/Deviance_(statistics)).
///
/// # See also
///
/// [`cash`] drops the terms of the data only; [`cstat_expected`] gives its mean.
///
/// # References
///
/// Method: `docs/methods/cash.md#cstat`.
/// The definition or the derivation is in the method section.
pub fn cstat<T: Float>(counts: &[u32], model: &[T]) -> Result<T, Error> {
    check_lengths(counts, model)?;
    let mut sum = T::ZERO;
    for (&n, &m) in counts.iter().zip(model.iter()) {
        check_count("counts", n)?;
        check_mean("model", m)?;
        if n == 0 && m <= T::ZERO {
            continue;
        }
        sum = sum + cstat_term(n, m)?;
    }
    finite(sum)
}

/// Gives you the mean and the variance of the C statistic when the counts follow the model.
/// You need them to judge a value of [`cstat`].
///
/// For each bin, the sums over `n` of `P(n; m) c` and `P(n; m) c^2`, `c = 2 m h(n/m - 1)`, `P`
/// the Poisson probability. The variance of a bin is `sum P (c - mean)^2`. The counts run from
/// `m - 12 sqrt(m)` (not below 0) to `m + 12 sqrt(m) + 40`; the probability outside is below
/// `2^-80`. The bins are added. The parameters are taken as known, not fitted.
///
/// # Usage
///
/// `model` is a slice of expected counts, each above 0 and at most 900000, at least 1 element.
/// The result is `[mean, variance]`, dimensionless. Large `m` gives about `[1, 2]` per bin.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"model"` empty, a value not finite, not above 0, or above 900000.
/// [`Error::NoValue`] when a sum is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cstat_expected;
/// let [mean, var] = cstat_expected(&[10000.0_f64]).unwrap();
/// assert!((mean - 1.0).abs() < 1e-4);
/// assert!((var - 2.0).abs() < 1e-3);
/// ```
///
/// # How it fits
///
/// The statistic is [`cstat`]. The terms use the same Poisson probability as
/// [`crate::poisson_pmf`]. To read more, see
/// [Poisson distribution](https://en.wikipedia.org/wiki/Poisson_distribution).
///
/// # See also
///
/// [`cstat`] is the statistic; [`wstat`] has a background without a model.
///
/// # References
///
/// Method: `docs/methods/cash.md#cstat_expected`.
/// The definition or the derivation is in the method section.
pub fn cstat_expected<T: Float>(model: &[T]) -> Result<[T; 2], Error> {
    if model.is_empty() {
        return Err(invalid("model", "must have at least 1 element"));
    }
    let mut mean_sum = T::ZERO;
    let mut var_sum = T::ZERO;
    for &m in model {
        check_positive("model", m)?;
        if m > T::from_u32(900_000) {
            return Err(invalid("model", "must be at most 900000"));
        }
        let width = T::from(12) * m.sqrt();
        let lo = m - width;
        let hi = (m + width) + T::from(40);
        let mut mean = T::ZERO;
        let mut n = 0_u32;
        while T::from_u32(n) <= hi && n <= crate::MAX_COUNT {
            if T::from_u32(n) >= lo {
                mean = mean + pmf(n, m) * cstat_term(n, m)?;
            }
            n += 1;
        }
        let mut var = T::ZERO;
        n = 0;
        while T::from_u32(n) <= hi && n <= crate::MAX_COUNT {
            if T::from_u32(n) >= lo {
                let dev = cstat_term(n, m)? - mean;
                var = var + pmf(n, m) * (dev * dev);
            }
            n += 1;
        }
        mean_sum = mean_sum + mean;
        var_sum = var_sum + var;
    }
    Ok([finite(mean_sum)?, finite(var_sum)?])
}

/// Gives you the W statistic: Poisson data with a Poisson background that has no model. You
/// need it for an on region and an off region with a free background in every bin.
///
/// In bin `i` the on count follows `Poisson(s_i + b_i)` and the off count follows
/// `Poisson(tau b_i)`. Each `b_i` is set to its best value for the given `s_i`
/// ([`crate::onoff_profile_b`]). `W = sum_i 2 [s_i + (1+tau) b_i - n_on ln(s_i + b_i) - n_off
/// ln(tau b_i) - n_on (1 - ln n_on) - n_off (1 - ln n_off)]`, where a term with a count of 0 is
/// 0. This is the sum of [`crate::onoff_q`] over the bins.
///
/// # Usage
///
/// `on_counts` and `off_counts` are counts (each at most 1e6); `tau` is the off exposure divided
/// by the on exposure, above 0; `model_signal` are the expected signal counts in the on region,
/// 0 or more. The slices have the same length, at least 1. The result is dimensionless and at
/// least 0. The best `b_i` can be 0 when the off count is 0; `W` then does not follow the
/// chi-square law closely.
///
/// # Errors
///
/// [`Error::InvalidInput`]: a slice empty or of another length; a count above [`MAX_COUNT`](crate::MAX_COUNT);
/// `"tau"` not finite or not above 0; `"s"` not finite or below 0. [`Error::NoValue`] as for
/// [`crate::onoff_q`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::{onoff_q, wstat};
/// let w = wstat(&[10, 3], &[20, 4], 2.0_f64, &[3.0, 1.0]).unwrap();
/// let q = onoff_q(10, 20, 2.0_f64, 3.0).unwrap() + onoff_q(3, 4, 2.0_f64, 1.0).unwrap();
/// assert!((w - q).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// This function calls [`crate::onoff_q`] for each bin. [`cstat`] is the case of a known
/// background. To read more, see
/// [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).
///
/// # See also
///
/// [`cstat`] for a modelled background; [`crate::li_ma_z`] for one bin at zero signal.
///
/// # References
///
/// Method: `docs/methods/cash.md#wstat`.
/// The definition or the derivation is in the method section.
pub fn wstat<T: Float>(
    on_counts: &[u32],
    off_counts: &[u32],
    tau: T,
    model_signal: &[T],
) -> Result<T, Error> {
    if on_counts.is_empty() {
        return Err(invalid("on_counts", "must have at least 1 element"));
    }
    if off_counts.len() != on_counts.len() {
        return Err(invalid("off_counts", "must have the length of on_counts"));
    }
    if model_signal.len() != on_counts.len() {
        return Err(invalid("model_signal", "must have the length of on_counts"));
    }
    let mut sum = T::ZERO;
    for ((&n_on, &n_off), &s) in on_counts
        .iter()
        .zip(off_counts.iter())
        .zip(model_signal.iter())
    {
        sum = sum + onoff_q(n_on, n_off, tau, s)?;
    }
    finite(sum)
}

#[rustfmt::skip]
#[path = "generated/cash.rs"]
mod forms;
pub use forms::*;

// Independent bin-signal deviations with one shared measured exposure ratio.
use crate::uncertain::{self, Measured, Unavailable, Uncertain, UncertainError};

/// W statistic for measured bin signals and a shared measured exposure ratio.
///
/// Counts are exact. `work` has the signal length and receives nominal signals, so the
/// plain function runs without allocation. Signal inputs are independent of each other and tau.
/// At the profiled background, the envelope slopes are `2 (1 - n_on / (s+b))` and
/// `2 (b - n_off / tau)`. Tau's slopes are summed before its deviation is applied.
/// Precision: analytic first-order slopes in f64; the value is the plain result bit for bit.
///
/// # Errors
/// Plain errors, unequal work length, or a nonfinite deviation for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::{cash::wstat_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, 0.01).unwrap();
/// let r = wstat_u(&[10], &[20], m(2.0), &[m(3.0)], &mut [0.0]).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # Usage
///
/// Give independent measured inputs; settings and counts remain exact.
///
/// # See also
///
/// [`wstat`].
///
/// # References
///
/// Same method as `wstat`; see its entry.
pub fn wstat_u<T: Float>(
    on_counts: &[u32],
    off_counts: &[u32],
    tau: Measured<T>,
    model_signal: &[Measured<T>],
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    if work.len() != model_signal.len() {
        return Err(invalid("work", "must have the length of model_signal").into());
    }
    for (o, s) in work.iter_mut().zip(model_signal) {
        *o = s.value();
    }
    let value = wstat(on_counts, off_counts, tau.value(), work)?;
    let t = tau.value().to_f64();
    let ut = tau.std_dev().to_f64();
    let mut warning = uncertain::near_limit("tau", t, ut, 0.0, f64::INFINITY);
    let mut spread = 0.0;
    let mut tau_slope = 0.0;
    for ((on, off), s) in on_counts.iter().zip(off_counts).zip(model_signal) {
        let signal = s.value().to_f64();
        let us = s.std_dev().to_f64();
        if ut <= 0.0 && us <= 0.0 {
            continue;
        }
        let b = crate::onoff_profile_b(*on, *off, t, signal)?;
        if us > 0.0 {
            let slope = if *on == 0 {
                2.0
            } else {
                2.0 * (1.0 - f64::from(*on) / (signal + b))
            };
            spread = libm::hypot(spread, slope * us);
            warning = warning
                .or_else(|| uncertain::near_limit("model_signal", signal, us, 0.0, f64::INFINITY));
        }
        if ut > 0.0 {
            tau_slope += 2.0 * (b - f64::from(*off) / t);
        }
    }
    let std_dev = T::from_f64(libm::hypot(spread, tau_slope * ut));
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "W statistic deviation out of range",
        }));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}
