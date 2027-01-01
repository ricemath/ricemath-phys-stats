//! The Feldman-Cousins interval of the mean `m >= 0` of a Gaussian with one measured value `x`
//! and standard deviation 1.
//!
//! Source: G. J. Feldman and R. D. Cousins, the order rule as the task
//! text states it (`read: via` the task text; no equation number was read). For each `m` the
//! values `x` are ranked by `R = exp(-(x - m)^2 / 2) / exp(-(x - mb)^2 / 2)` with
//! `mb = max(0, x)`. So `ln R = -(x - m)^2 / 2` for `x >= 0` and `ln R = x m - m^2 / 2` for
//! `x < 0`. The acceptance interval `[x1, x2]` has `R(x1) = R(x2)` and
//! `Phi(x2 - m) - Phi(x1 - m) = cl`.
//!
//! Method (the first two steps are the acceptance interval of one `m`, with `d` the two-sided
//! normal quantile of `cl`, `d = Phi^-1((1 + cl) / 2)`):
//!
//! 1. `m >= d`: `x1 = m - d`, `x2 = m + d` (the interval is symmetric around `m`).
//! 2. `m < d`: `x1 < 0` and `x2 = m + sqrt(m^2 - 2 x1 m)`. The root of
//!    `Q(x2 - m) + Phi(x1 - m) = 1 - cl` in `x1` (the sum of the two tails; it rises with `x1`)
//!    is found with a bracket: the upper end is 0, the lower end starts at -1 and doubles. Then
//!    the bracket is halved until no value of the type lies inside.
//! 3. The upper end of the confidence interval is the `m` with `x1(m) = x`: `x + d` for
//!    `x >= 0`, else the root of the rising curve `x1(m)` in `(0, d)` by bisection.
//! 4. The lower end is the `m` with `x2(m) = x`: 0 when `x <= x2(0)` (`x2(0)` is the normal
//!    quantile of `cl` for `cl > 1/2`, else 0); `x - d` when `x >= 2 d`; else the root of the
//!    rising curve `x2(m)` in `(0, d)` by bisection.
//!
//! No allocation: the work memory is on the stack. Loops are bounded (400 steps).

use crate::error::{Error, check_finite, check_level, check_positive, invalid, no_value};
use crate::float::Float;
use crate::normal::{sf, z_from_p};

/// Steps of each bisection (the bracket is halved each time).
const STEPS: u32 = 400;

/// The two-sided quantile `d` of `cl` (`cl` checked).
fn half_width<T: Float>(cl: T) -> Result<T, Error> {
    z_from_p((T::ONE - cl) * T::HALF)
        .map_err(|_| no_value("the level is too close to 1 for the type"))
}

/// `x1` of the acceptance interval for `0 < m < d`.
fn x1_below<T: Float>(m: T, cl: T) -> Result<T, Error> {
    let target = T::ONE - cl;
    let tails = |x1: T| -> T {
        let x2m = (m * m - T::TWO * x1 * m).sqrt();
        sf(x2m) + sf(m - x1)
    };
    let mut hi = T::ZERO;
    let mut lo = -T::ONE;
    while tails(lo) > target {
        hi = lo;
        lo = lo * T::TWO;
        if !lo.is_finite() {
            return Err(no_value("the acceptance interval has no lower end"));
        }
    }
    for _ in 0..STEPS {
        let mid = lo + (hi - lo) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        if tails(mid) > target {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Ok(lo + (hi - lo) * T::HALF)
}

/// The acceptance interval `[x1, x2]` for `m >= 0` (checked `cl`, `d` its half width).
fn accept<T: Float>(m: T, cl: T, d: T) -> Result<[T; 2], Error> {
    if m >= d {
        return Ok([m - d, m + d]);
    }
    if m <= T::ZERO {
        let (x1, x2) = if cl >= T::HALF {
            (-T::INFINITY, z_from_p(T::ONE - cl)?)
        } else {
            (-z_from_p(T::HALF - cl)?, T::ZERO)
        };
        return Ok([x1, x2]);
    }
    let x1 = x1_below(m, cl)?;
    let x2 = m + (m * m - T::TWO * x1 * m).sqrt();
    Ok([x1, x2])
}

/// Gives you the acceptance interval of a bounded Gaussian mean. You need it to check the
/// coverage of the Feldman-Cousins interval.
///
/// For a mean `m >= 0` and a measured value of standard deviation 1, the interval `[x1, x2]` of
/// the values `x` that the order rule of Feldman and Cousins (as the task
/// text states it) accepts with the probability `cl`. At `m = 0` and `cl > 1/2` the lower end is
/// `-infinity`.
///
/// # Usage
///
/// `m` is the mean in units of the standard deviation: finite and at least 0. `cl` is a
/// dimensionless level in `(0, 1)`, for example 0.9. The result `[x1, x2]` is in the same units.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"m"` not finite or below 0; `"cl"` not finite or outside `(0, 1)`.
/// [`Error::NoValue`] when `cl` is too near 1 for the type.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::fc_gauss_acceptance;
/// // Far from the bound the interval is symmetric around m: m -+ 1.6449 at cl = 0.9.
/// let [x1, x2] = fc_gauss_acceptance(10.0_f64, 0.9).unwrap();
/// assert!((x1 - (10.0 - 1.644_853_626_951_472_7)).abs() < 1e-12);
/// assert!((x2 - (10.0 + 1.644_853_626_951_472_7)).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`fc_gauss_interval`] inverts these intervals. [`crate::fc_acceptance`] is the Poisson
/// counterpart.
///
/// # See also
///
/// [`fc_gauss_interval`], [`crate::fc_acceptance`].
///
/// # References
///
/// Method: `docs/methods/fc_gauss.md#fc_gauss_acceptance`.
/// Source: Feldman and Cousins (1998): the place is in the register; read directly.
pub fn fc_gauss_acceptance<T: Float>(m: T, cl: T) -> Result<[T; 2], Error> {
    check_finite("m", m)?;
    if m < T::ZERO {
        return Err(invalid("m", "must be at least 0"));
    }
    check_level("cl", cl)?;
    accept(m, cl, half_width(cl)?)
}

/// Gives you the confidence interval of a mean that cannot be negative, from one measured value
/// of standard deviation 1. You need it to report a limit near a physical bound.
///
/// The Feldman-Cousins interval `[m_lo, m_hi]` of `m >= 0` (order rule as
/// the task text states it): `m_lo` is the `m` with `x = x2(m)` (0 when there is none) and
/// `m_hi` is the `m` with `x = x1(m)`. Far above 0 it is `x -+ d` with `d` the two-sided normal
/// quantile.
///
/// # Usage
///
/// `x` is the measured value in units of the standard deviation (any finite sign). `cl` is a
/// dimensionless level in `(0, 1)`. The result is in the same units. For a level below 1/2 a
/// value `x` far below 0 can lie in no acceptance interval; then the result is an error.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"x"` not finite; `"cl"` not finite or outside `(0, 1)`.
/// [`Error::NoValue`] when `cl` is too near 1 for the type or `x` lies in no acceptance interval.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::fc_gauss_interval;
/// let [lo, hi] = fc_gauss_interval(5.0_f64, 0.9).unwrap();
/// assert!((lo - (5.0 - 1.644_853_626_951_472_7)).abs() < 1e-12);
/// assert!((hi - (5.0 + 1.644_853_626_951_472_7)).abs() < 1e-12);
/// // A value below 0 still gives a limit that is not negative.
/// let [lo, hi] = fc_gauss_interval(-1.0_f64, 0.9).unwrap();
/// assert!(lo == 0.0 && hi > 0.0);
/// ```
///
/// # How it fits
///
/// [`fc_gauss_acceptance`] gives the intervals that this function inverts;
/// [`fc_gauss_interval_sigma`] scales the value. [`crate::fc_interval`] is the Poisson form.
///
/// # See also
///
/// [`fc_gauss_acceptance`], [`fc_gauss_interval_sigma`].
///
/// # References
///
/// Method: `docs/methods/fc_gauss.md#fc_gauss_interval`.
/// Source: Feldman and Cousins (1998): the place is in the register; read directly.
pub fn fc_gauss_interval<T: Float>(x: T, cl: T) -> Result<[T; 2], Error> {
    check_finite("x", x)?;
    check_level("cl", cl)?;
    let d = half_width(cl)?;
    // Upper end: x1(m) = x; x1 rises with m.
    let m_hi = if x >= T::ZERO {
        x + d
    } else {
        let [x1_0, _] = accept(T::ZERO, cl, d)?;
        if x1_0 > x {
            return Err(no_value("x lies in no acceptance interval"));
        }
        let (mut lo, mut hi) = (T::ZERO, d);
        for _ in 0..STEPS {
            let mid = lo + (hi - lo) * T::HALF;
            if mid <= lo || mid >= hi {
                break;
            }
            if x1_below(mid, cl)? < x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo + (hi - lo) * T::HALF
    };
    // Lower end: x2(m) = x; x2 rises with m.
    let x2_0 = accept(T::ZERO, cl, d)?[1];
    let m_lo = if x <= x2_0 {
        T::ZERO
    } else if x >= T::TWO * d {
        x - d
    } else {
        let (mut lo, mut hi) = (T::ZERO, d);
        for _ in 0..STEPS {
            let mid = lo + (hi - lo) * T::HALF;
            if mid <= lo || mid >= hi {
                break;
            }
            if accept(mid, cl, d)?[1] < x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo + (hi - lo) * T::HALF
    };
    Ok([m_lo, m_hi])
}

/// Gives you the Feldman-Cousins interval of a bounded mean for a measurement with a known
/// standard deviation `sigma`. You need it when the value is not in units of its error.
///
/// `sigma * fc_gauss_interval(x / sigma, cl)`: the value `x` and the result are in the units of
/// `sigma`.
///
/// # Usage
///
/// `x` is finite, `sigma` is finite and above 0 (the same unit as `x`), `cl` is in `(0, 1)`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"x"` not finite; `"sigma"` not finite or not above 0; `"cl"` as
/// for [`fc_gauss_interval`]. [`Error::NoValue`] as for [`fc_gauss_interval`], or when `x / sigma`
/// or the scaled result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::{fc_gauss_interval, fc_gauss_interval_sigma};
/// let a = fc_gauss_interval_sigma(10.0_f64, 2.0, 0.9).unwrap();
/// let b = fc_gauss_interval(5.0_f64, 0.9).unwrap();
/// assert!((a[1] - 2.0 * b[1]).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// A scaled form of [`fc_gauss_interval`].
///
/// # See also
///
/// [`fc_gauss_interval`].
///
/// # References
///
/// Method: `docs/methods/fc_gauss.md#fc_gauss_interval_sigma`.
/// Source: Feldman and Cousins (1998): no locator yet; not read.
pub fn fc_gauss_interval_sigma<T: Float>(x: T, sigma: T, cl: T) -> Result<[T; 2], Error> {
    check_finite("x", x)?;
    check_positive("sigma", sigma)?;
    let [lo, hi] = fc_gauss_interval(x / sigma, cl)?;
    let (lo, hi) = (lo * sigma, hi * sigma);
    if lo.is_finite() && hi.is_finite() {
        Ok([lo, hi])
    } else {
        Err(no_value("the scaled interval is not finite"))
    }
}

#[rustfmt::skip]
#[path = "generated/fc_gauss.rs"]
mod forms;
pub use forms::*;

pub use crate::uncertain_rest::{
    fc_gauss_acceptance_u, fc_gauss_interval_sigma_u, fc_gauss_interval_u,
};
