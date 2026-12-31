//! Classical (Neyman) confidence limits for the mean of a Poisson count with no background:
//! the one-sided upper and lower limits and the central interval (Garwood).
//!
//! Design point P8 (`PLAN.md`). With `alpha = 1 - cl`, the upper limit `mu_up` of `n`
//! observed events solves `P(N <= n; mu_up) = alpha`, and the lower limit `mu_lo` solves
//! `P(N >= n; mu_lo) = alpha` (`mu_lo = 0` for `n = 0`). The central interval puts
//! `alpha / 2` on each side. These are the limits that the chi-square quantiles give,
//! `mu_up = chi2_quantile(cl, 2 n + 2) / 2`.
//!
//! Method (the fixtures were measured with this operation order): `alpha = 1 - cl` (for the
//! central interval `alpha = (1 - cl) * 0.5`); the root of `mu -> cdf(n, mu) - alpha`
//! (upper, first probe `n + 1`) and of `mu -> alpha - sf(n, mu)` (lower, first probe `n`) by
//! `crate::solve::root_decreasing` from `lo = 0`, with `cdf` and `sf` of [`crate::poisson`].

use crate::error::{Error, check_count, check_level};
use crate::float::Float;
use crate::poisson::{cdf, pmf, sf};
use crate::solve::root_decreasing;
use crate::uncertain::{self, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError};

/// Tells you the largest average that still fits a count of `n` events at your confidence level.
/// You need it when you saw few events and want a ceiling.
///
/// The classical upper limit `mu_up` at confidence level `cl` for the mean of a Poisson
/// count, when `n` events are observed: `P(N <= n; mu_up) = 1 - cl`.
///
/// # Usage
///
/// Set a one-sided classical upper bound on a Poisson mean with no background;
/// use [`central_interval`] for a two-sided interval or
/// [`crate::cls_upper_limit`] for a CLs signal bound with known background.
/// `n` is an observed event count in `[0, 10^6]`; `cl` is a finite fractional
/// confidence level in `(0, 1)`. The result is an expected event count.
/// Do not subtract a background count from `n`; supply `cl`, not `1 - cl`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT); `"cl"` not finite
/// or outside `(0, 1)`. [`Error::NoValue`] if the root search encounters a NaN
/// probability or cannot find a finite upper bracket.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::upper_limit;
/// let up = upper_limit(0, 0.9_f64).unwrap(); // ln 10
/// assert!((up - 2.302_585_092_994_046).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`lower_limit`] for a floor and [`central_interval`] for both ends. With a known background,
/// use [`crate::cls_upper_limit`] or [`crate::fc_interval`] instead. To read more, see [confidence
/// interval for a Poisson
/// mean](https://en.wikipedia.org/wiki/Poisson_distribution#Confidence_interval).
///
/// # See also
///
/// [`lower_limit`] gives a one-sided lower bound;
/// [`central_interval`] splits the excluded probability equally between tails;
/// [`crate::cls_upper_limit`] includes a known background using CLs.
///
/// # References
///
/// Method: `docs/methods/limits.md#upper_limit`.
/// Source: Garwood (1936): no locator yet; not read.
pub fn upper_limit<T: Float>(n: u32, cl: T) -> Result<T, Error> {
    check_count("n", n)?;
    check_level("cl", cl)?;
    upper_at(n, T::ONE - cl)
}

/// Tells you the smallest average that still fits a count of `n` events at your confidence level.
/// You need it when you want a floor.
///
/// The classical lower limit `mu_lo` at confidence level `cl` for the mean of a Poisson
/// count, when `n` events are observed: `P(N >= n; mu_lo) = 1 - cl`, and 0 for `n = 0`.
///
/// # Usage
///
/// Set a one-sided classical lower bound on a Poisson mean with no background;
/// use [`central_interval`] for a two-sided interval instead.
/// `n` is an observed event count in `[0, 10^6]`; `cl` is a finite fractional
/// confidence level in `(0, 1)`. The result is an expected event count.
/// Zero observed events give a zero lower bound. Do not subtract a background
/// from `n` or use a percentage for `cl`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT); `"cl"` not finite
/// or outside `(0, 1)`. [`Error::NoValue`] if the root search encounters a NaN
/// probability or cannot find a finite upper bracket.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::lower_limit;
/// assert_eq!(lower_limit(0, 0.9_f64), Ok(0.0));
/// let lo = lower_limit(1, 0.9_f64).unwrap(); // -ln 0.9
/// assert!((lo - 0.105_360_515_657_826_28).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`upper_limit`] for a ceiling and [`central_interval`] for both ends. With a known
/// background, use [`crate::fc_interval`]. To read more, see [confidence interval for a Poisson
/// mean](https://en.wikipedia.org/wiki/Poisson_distribution#Confidence_interval).
///
/// # See also
///
/// [`upper_limit`] gives a one-sided upper bound;
/// [`central_interval`] gives both central endpoints.
///
/// # References
///
/// Method: `docs/methods/limits.md#lower_limit`.
/// Source: Garwood (1936): no locator yet; not read.
pub fn lower_limit<T: Float>(n: u32, cl: T) -> Result<T, Error> {
    check_count("n", n)?;
    check_level("cl", cl)?;
    lower_at(n, T::ONE - cl)
}

/// Gives you a low and a high value for the average that fit a count of `n` events. You need it for
/// a two-sided range.
///
/// The central confidence interval `[mu_lo, mu_up]` at confidence level `cl` for the mean of
/// a Poisson count (Garwood): `(1 - cl) / 2` on each side.
///
/// # Usage
///
/// Report a central two-sided Poisson-mean interval with no background;
/// use [`upper_limit`] or [`lower_limit`] for a one-sided bound instead.
/// `n` is an observed event count in `[0, 10^6]`; `cl` is a finite fractional
/// confidence level in `(0, 1)`. Returns `[lower, upper]` in expected event counts.
/// The excluded probability is split equally between the tails; using `cl` for
/// each separate one-sided bound does not give this central interval.
/// Use [`crate::fc_interval`] for Feldman-Cousins signal bounds with background.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` above [`MAX_COUNT`](crate::MAX_COUNT); `"cl"` not finite
/// or outside `(0, 1)`. [`Error::NoValue`] if the root search encounters a NaN
/// probability or cannot find a finite upper bracket.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::central_interval;
/// let [lo, up] = central_interval(0, 0.9_f64).unwrap(); // [0, ln 20]
/// assert_eq!(lo, 0.0);
/// assert!((up - 2.995_732_273_553_991).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`upper_limit`] or [`lower_limit`] when you need only one side. With a known background, use
/// [`crate::fc_interval`]. To read more, see [confidence interval for a Poisson
/// mean](https://en.wikipedia.org/wiki/Poisson_distribution#Confidence_interval).
///
/// # See also
///
/// [`upper_limit`] and [`lower_limit`] give one-sided bounds;
/// [`crate::fc_interval`] gives Feldman-Cousins bounds with known background.
///
/// # References
///
/// Method: `docs/methods/limits.md#central_interval`.
/// Source: Garwood (1936): no locator yet; not read.
pub fn central_interval<T: Float>(n: u32, cl: T) -> Result<[T; 2], Error> {
    check_count("n", n)?;
    check_level("cl", cl)?;
    let alpha = (T::ONE - cl) * T::HALF;
    Ok([lower_at(n, alpha)?, upper_at(n, alpha)?])
}

fn upper_at<T: Float>(n: u32, alpha: T) -> Result<T, Error> {
    root_decreasing(
        |mu| Ok(cdf(n, mu) - alpha),
        T::ZERO,
        T::from_u32(n) + T::ONE,
    )
}

fn lower_at<T: Float>(n: u32, alpha: T) -> Result<T, Error> {
    if n == 0 {
        return Ok(T::ZERO);
    }
    root_decreasing(|mu| Ok(alpha - sf(n, mu)), T::ZERO, T::from_u32(n))
}

/// The result of a `_propagate` call with the one input `cl` (crate-internal).
fn cl_result<T: Float>(
    v: T,
    g: [f64; 1],
    std_dev: &[T; 1],
    correlation: Option<&[[T; 1]; 1]>,
    c: f64,
) -> Result<Propagated<T, 1>, UncertainError> {
    let (u, r) = uncertain::inputs(std_dev, &["cl"], correlation)?;
    let sd = u.first().copied().unwrap_or(0.0);
    let warning = uncertain::near_limit("cl", c, sd, 0.0, 1.0);
    uncertain::finish(v, g, &u, r.as_ref(), warning, "the slope is not finite")
}

/// The uncertain form of [`upper_limit`]: `cl` is a [`Measured`], `n` stays a plain count.
///
/// The limit solves an equation in `mu`, so the slope is the implicit derivative
/// `1 / P(n; mu_up)`. The value has the bits of the plain call.
///
/// # Usage
///
/// Give `cl` as a [`Measured`] (dimensionless, in `(0, 1)`). When `cl` +/- 2 standard
/// deviations leaves `(0, 1)` the result has the `near_limit` warning for `cl`. There is no
/// seam. A result whose standard deviation is not finite is an error.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::limits::{upper_limit, upper_limit_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = upper_limit_u(3, Measured::new(0.9_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), upper_limit(3, 0.9_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`upper_limit_propagate`] gives the gradient too.
///
/// # See also
///
/// [`lower_limit_u`] for the other limit.
///
/// # References
///
/// Same method as `upper_limit`; see its entry.
pub fn upper_limit_u<T: Float>(n: u32, cl: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    upper_limit_propagate(n, [cl.value()], [cl.std_dev()], None).map(|p| p.output)
}

/// The lower-level form of [`upper_limit_u`]: arrays, optional correlation matrix, full gradient.
///
/// # Usage
///
/// The gradient holds the slope `1 / P(n; mu_up)`, also when `cl` is exact.
///
/// # Errors
///
/// Same errors as [`upper_limit_u`], and [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`] for bad inputs.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::limits::upper_limit_propagate;
/// let p = upper_limit_propagate(3, [0.9_f64], [0.0], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # How it fits
///
/// [`upper_limit_u`] calls this function.
///
/// # See also
///
/// [`lower_limit_u`] for the other limit.
///
/// # References
///
/// Same method as `upper_limit`; see its entry.
pub fn upper_limit_propagate<T: Float>(
    n: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [cl] = value;
    let v = upper_limit(n, cl)?;
    let mu = v.to_f64();
    let g = [1.0 / pmf(n, mu)];
    cl_result(v, g, &std_dev, correlation, cl.to_f64())
}

/// The uncertain form of [`lower_limit`]: `cl` is a [`Measured`], `n` stays a plain count.
///
/// The limit solves an equation in `mu`, so the slope is the implicit derivative
/// `-1 / P(n-1; mu_lo)` (0 for `n = 0`). The value has the bits of the plain call.
///
/// # Usage
///
/// Give `cl` as a [`Measured`] (dimensionless, in `(0, 1)`). When `cl` +/- 2 standard
/// deviations leaves `(0, 1)` the result has the `near_limit` warning for `cl`. There is no
/// seam. A result whose standard deviation is not finite is an error.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::limits::{lower_limit, lower_limit_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = lower_limit_u(3, Measured::new(0.9_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), lower_limit(3, 0.9_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`lower_limit_propagate`] gives the gradient too.
///
/// # See also
///
/// [`upper_limit_u`] for the other limit.
///
/// # References
///
/// Same method as `lower_limit`; see its entry.
pub fn lower_limit_u<T: Float>(n: u32, cl: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    lower_limit_propagate(n, [cl.value()], [cl.std_dev()], None).map(|p| p.output)
}

/// The lower-level form of [`lower_limit_u`]: arrays, optional correlation matrix, full gradient.
///
/// # Usage
///
/// The gradient holds the slope `-1 / P(n-1; mu_lo)` (0 for `n = 0`), also when `cl` is exact.
///
/// # Errors
///
/// Same errors as [`lower_limit_u`], and [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`] for bad inputs.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::limits::lower_limit_propagate;
/// let p = lower_limit_propagate(3, [0.9_f64], [0.0], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # How it fits
///
/// [`lower_limit_u`] calls this function.
///
/// # See also
///
/// [`upper_limit_u`] for the other limit.
///
/// # References
///
/// Same method as `lower_limit`; see its entry.
pub fn lower_limit_propagate<T: Float>(
    n: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [cl] = value;
    let v = lower_limit(n, cl)?;
    let mu = v.to_f64();
    let g = [n.checked_sub(1).map_or(0.0, |k| -1.0 / pmf(k, mu))];
    cl_result(v, g, &std_dev, correlation, cl.to_f64())
}

/// The uncertain form of [`central_interval`]: `[lower, upper]`, each end a [`Field`].
///
/// With `alpha = (1 - cl) / 2` on each side, the slopes are `-1 / (2 P(n-1; mu_lo))` and
/// `1 / (2 P(n; mu_up))`. The value has the bits of the plain call.
///
/// # Usage
///
/// Give `cl` as a [`Measured`]. An end whose standard deviation is not finite is unavailable
/// with a reason, and the other end is normal. The `near_limit` warning is as for
/// [`upper_limit_u`].
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// both ends are unavailable.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::limits::{central_interval, central_interval_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = central_interval_u(3, Measured::new(0.9_f64, 0.01).unwrap()).unwrap();
/// let plain = central_interval(3, 0.9_f64).unwrap();
/// assert_eq!(r[0].unwrap().value.to_bits(), plain[0].to_bits());
/// assert_eq!(r[1].unwrap().value.to_bits(), plain[1].to_bits());
/// ```
///
/// # How it fits
///
/// [`central_interval_propagate`] gives the gradients too.
///
/// # See also
///
/// [`upper_limit_u`] for one side.
///
/// # References
///
/// Same method as `central_interval`; see its entry.
pub fn central_interval_u<T: Float>(
    n: u32,
    cl: Measured<T>,
) -> Result<[Field<T>; 2], UncertainError> {
    let [lo, up] = central_interval_propagate(n, [cl.value()], [cl.std_dev()], None)?;
    match (lo, up) {
        (Err(a), Err(_)) => Err(UncertainError::Unavailable(a)),
        (lo, up) => Ok([lo.map(|p| p.output), up.map(|p| p.output)]),
    }
}

/// The lower-level form of [`central_interval_u`]: one [`Propagated`] (or the reason) for each end.
///
/// # Usage
///
/// Each gradient holds the slope of that end, also when `cl` is exact.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and
/// [`UncertainError::Plain`]; an end with no finite slope is `Err(Unavailable)` in the array.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::limits::central_interval_propagate;
/// let [lo, up] = central_interval_propagate(3, [0.9_f64], [0.0], None).unwrap();
/// assert!(lo.unwrap().gradient[0] < 0.0 && up.unwrap().gradient[0] > 0.0);
/// ```
///
/// # How it fits
///
/// [`central_interval_u`] calls this function.
///
/// # See also
///
/// [`upper_limit_propagate`] for one side.
///
/// # References
///
/// Same method as `central_interval`; see its entry.
pub fn central_interval_propagate<T: Float>(
    n: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<[Result<Propagated<T, 1>, Unavailable>; 2], UncertainError> {
    let [cl] = value;
    let [lo, up] = central_interval(n, cl)?;
    let c = cl.to_f64();
    let g_lo = n.checked_sub(1).map_or(0.0, |k| -0.5 / pmf(k, lo.to_f64()));
    let g_up = 0.5 / pmf(n, up.to_f64());
    let mut out = [
        Err(Unavailable { reason: "" }),
        Err(Unavailable { reason: "" }),
    ];
    for (slot, (v, g)) in out.iter_mut().zip([(lo, g_lo), (up, g_up)]) {
        *slot = match cl_result(v, [g], &std_dev, correlation, c) {
            Ok(p) => Ok(p),
            Err(UncertainError::Unavailable(u)) => Err(u),
            Err(e) => return Err(e),
        };
    }
    Ok(out)
}

#[rustfmt::skip]
#[path = "generated/limits.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{central_interval, lower_limit, upper_limit};
    use crate::poisson::{poisson_cdf, poisson_sf};
    use crate::{Error, Float};

    #[test]
    fn limits_solve_their_equations() {
        for n in [0_u32, 1, 2, 5, 10, 100] {
            let up = upper_limit(n, 0.95_f64).unwrap();
            let p = poisson_cdf(n, up).unwrap();
            assert!(Float::abs(p - 0.05) <= 1e-14, "{n} {p}");
            if n > 0 {
                let lo = lower_limit(n, 0.95_f64).unwrap();
                let q = poisson_sf(n, lo).unwrap();
                assert!(Float::abs(q - 0.05) <= 1e-14, "{n} {q}");
                let [a, b] = central_interval(n, 0.9_f64).unwrap();
                assert!(Float::abs(a - lo) <= 1e-12 * lo, "{n}");
                assert!(Float::abs(b - up) <= 1e-12 * up, "{n}");
            }
        }
    }

    #[test]
    fn input_rules() {
        assert!(matches!(
            upper_limit(1_000_001, 0.9_f64),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        for bad in [0.0_f32, 1.0, f32::NAN] {
            assert!(matches!(
                lower_limit(3, bad),
                Err(Error::InvalidInput { name: "cl", .. })
            ));
        }
    }
}
