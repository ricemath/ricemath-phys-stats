//! The regularized incomplete beta function and its inverse.
//!
//! `beta_cdf(x, a, b)` is `I_x(a, b) = (1 / B(a, b))` times the integral from 0 to `x` of
//! `t^(a-1) (1-t)^(b-1)`, the distribution function of the beta law. `beta_quantile(p, a, b)` is
//! its inverse. Both are derived from the definition; no paper is a source. The continued
//! fraction is the classical one of the incomplete beta function (method name: continued
//! fraction of the incomplete beta function, `read: none`, `locator: missing`).
//!
//! Method of `beta_cdf`: `I_x(a,b) = x^a (1-x)^b / (a B(a,b)) / (1 + d_1/(1 + d_2/(1 + ...)))`
//! with `d_(2m+1) = -(a+m)(a+b+m) x / ((a+2m)(a+2m+1))` and
//! `d_(2m) = m (b-m) x / ((a+2m-1)(a+2m))`. It is used for `x <= (a+1)/(a+b+2)`; else
//! `I_x(a,b) = 1 - I_(1-x)(b,a)`. The convergents are formed by the
//! ratios of successive convergents (the form with a guard against a zero denominator). The loop stops when one more term changes
//! the value by less than the epsilon of the type; after 100000 terms the result is
//! [`Error::NoValue`].
//!
//! The factor `x^a (1-x)^b / B(a,b)` is written in the saddle-point form
//! `sqrt(a b / (2 pi (a+b))) exp(e(a+b) - e(a) - e(b) - bd0(a, (a+b) x) - bd0(b, (a+b) (1-x)))`
//! with `e(z) = ln Gamma(z) - (z - 1/2) ln z + z - ln sqrt(2 pi)` (the Stirling remainder, a
//! series for `z >= 15`) and `bd0(u, mu) = u ln(u / mu) + mu - u`. No difference of large
//! `ln_gamma` values remains.
//!
//! Measured accuracy: see `docs/expansion/fraction-intervals-and-cash-rs.md`.

use crate::error::{Error, check_finite, check_level, invalid, no_value};
use crate::float::Float;

/// The largest shape parameter that `beta_cdf` and `beta_quantile` accept.
const MAX_SHAPE: u32 = 2_000_000;
/// The largest number of terms of the continued fraction.
const MAX_TERMS: u32 = 100_000;

fn check_shape<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v <= T::ZERO {
        return Err(invalid(name, "must be above 0"));
    }
    if v > T::from_u32(MAX_SHAPE) {
        return Err(invalid(name, "must be at most 2e6"));
    }
    Ok(())
}

/// `ln Gamma(z) - (z - 1/2) ln z + z - ln sqrt(2 pi)` for `z > 0`.
fn stirling_remainder<T: Float>(z: T) -> T {
    if z < T::from(15) {
        let ls = T::HALF * T::TAU.ln();
        return ((z.ln_gamma() - (z - T::HALF) * z.ln()) + z) - ls;
    }
    let s0 = T::ONE / T::from(12);
    let s1 = T::ONE / T::from(360);
    let s2 = T::ONE / T::from(1260);
    let s3 = T::ONE / T::from(1680);
    let s4 = T::ONE / T::from(1188);
    let z2 = z * z;
    (s0 - (s1 - (s2 - (s3 - s4 / z2) / z2) / z2) / z2) / z
}

/// `u ln(u / mu) + mu - u` for `u > 0`, `mu > 0`, without cancellation near `u = mu`.
fn bd0<T: Float>(u: T, mu: T) -> T {
    let d = u - mu;
    let sum = u + mu;
    if d.abs() < sum / T::from(10) {
        let v = d / sum;
        let mut s = d * v;
        let mut ej = (T::TWO * u) * v;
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
        (u * (u / mu).ln() + mu) - u
    }
}

/// `x^a y^b / B(a, b)` with `y = 1 - x`, for `0 < x < 1`.
fn density_factor<T: Float>(x: T, y: T, a: T, b: T) -> T {
    let ab = a + b;
    let lead = ((a * b) / (T::TAU * ab)).sqrt();
    let corr = (stirling_remainder(ab) - stirling_remainder(a)) - stirling_remainder(b);
    let dev = bd0(a, ab * x) + bd0(b, ab * y);
    lead * (corr - dev).exp()
}

/// `1 / (1 + d_1 / (1 + d_2 / ...))` by the ratio form of the continued fraction with the
/// guard against a zero denominator: `f = f * C * D`, `D = 1 / (1 + a D)`, `C = 1 + a / C`.
fn fraction_tail<T: Float>(x: T, a: T, b: T) -> Result<T, Error> {
    let tiny = T::from_f64(1e-30); // exact-ok: guard against a zero denominator, not a formula number
    let mut f = tiny;
    let mut c = tiny;
    let mut dd = T::ZERO;
    for j in 1..=MAX_TERMS {
        let num = if j == 1 {
            T::ONE
        } else {
            let i = j - 1;
            let xm = T::from_u32(i / 2);
            if i % 2 == 1 {
                let den = (a + T::TWO * xm) * (a + T::TWO * xm + T::ONE);
                -(((a + xm) * (a + b + xm)) * x) / den
            } else {
                let den = (a + T::TWO * xm - T::ONE) * (a + T::TWO * xm);
                ((xm * (b - xm)) * x) / den
            }
        };
        dd = T::ONE + num * dd;
        if dd.abs() < tiny {
            dd = tiny;
        }
        c = T::ONE + num / c;
        if c.abs() < tiny {
            c = tiny;
        }
        dd = T::ONE / dd;
        let delta = c * dd;
        f = f * delta;
        if !f.is_finite() {
            return Err(no_value("the continued fraction is not finite"));
        }
        if (delta - T::ONE).abs() <= T::EPSILON {
            return Ok(f);
        }
    }
    Err(no_value("the continued fraction did not converge"))
}

/// `I_x(a, b)` by the continued fraction; `0 < x < 1`, `y = 1 - x`.
fn direct<T: Float>(x: T, y: T, a: T, b: T) -> Result<T, Error> {
    let tail = fraction_tail(x, a, b)?;
    Ok((density_factor(x, y, a, b) / a) * tail)
}

/// `I_x(a, b)` without the input checks.
fn cdf_unchecked<T: Float>(x: T, a: T, b: T) -> Result<T, Error> {
    if x <= T::ZERO {
        return Ok(T::ZERO);
    }
    if x >= T::ONE {
        return Ok(T::ONE);
    }
    let y = T::ONE - x;
    let v = if x <= (a + T::ONE) / (a + b + T::TWO) {
        direct(x, y, a, b)?
    } else {
        T::ONE - direct(y, x, b, a)?
    };
    Ok(v.max(T::ZERO).min(T::ONE))
}

/// Gives you the probability that a beta random variable is at most `x`: the regularized
/// incomplete beta function `I_x(a, b)`. You need it for the intervals of a fraction.
///
/// `I_x(a, b) = (1 / B(a, b))` times the integral from 0 to `x` of `t^(a-1) (1-t)^(b-1)`.
/// `a = b = 1` gives `x`; `I_x(a, b) = 1 - I_(1-x)(b, a)`.
///
/// # Usage
///
/// Use it as the distribution function of a beta law, for example the posterior of a
/// binomial fraction. `x` is a dimensionless number in `[0, 1]`; `a` and `b` are finite,
/// above 0 and at most 2000000. The result is dimensionless in `[0, 1]`. For the measured
/// accuracy see the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"x"` not finite or outside `[0, 1]`; `"a"` or `"b"` not finite,
/// not above 0, or above 2000000. [`Error::NoValue`] when the continued fraction does not
/// converge in 100000 terms or is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::beta_cdf;
/// // a = b = 1 is the uniform law: I_x = x.
/// let v = beta_cdf(0.3_f64, 1.0, 1.0).unwrap();
/// assert!((v - 0.3).abs() < 1e-14);
/// // I_x(a, 1) = x^a.
/// let w = beta_cdf(0.5_f64, 3.0, 1.0).unwrap();
/// assert!((w - 0.125).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`beta_quantile`] inverts this function; [`crate::fraction_interval_bayes`] and
/// [`crate::fraction_interval_exact`] use that inverse. To read more, see
/// [beta distribution](https://en.wikipedia.org/wiki/Beta_distribution).
///
/// # See also
///
/// [`beta_quantile`] is the inverse; [`crate::poisson_cdf`] is the Poisson counterpart.
///
/// # References
///
/// Method: `docs/methods/beta.md#beta_cdf`.
/// The definition or the derivation is in the method section.
pub fn beta_cdf<T: Float>(x: T, a: T, b: T) -> Result<T, Error> {
    check_finite("x", x)?;
    if x < T::ZERO || x > T::ONE {
        return Err(invalid("x", "must be in [0, 1]"));
    }
    check_shape("a", a)?;
    check_shape("b", b)?;
    cdf_unchecked(x, a, b)
}

/// Gives you the smallest `x` with `beta_cdf(x, a, b) >= p`: the quantile of a beta law. You
/// need it for the ends of an interval of a fraction.
///
/// Bisection on 0 to 1 until no value of the float type lies between the ends.
///
/// # Usage
///
/// `p` is a dimensionless probability, above 0 and below 1. `a` and `b` are finite, above 0 and
/// at most 2000000. The result is a dimensionless number in `(0, 1]`. The call takes up to about
/// 1100 evaluations of [`beta_cdf`] when the result is tiny.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"p"` not finite or not in `(0, 1)`; `"a"` or `"b"` not finite, not
/// above 0, or above 2000000. [`Error::NoValue`] when the result is below the smallest normal
/// number, or when [`beta_cdf`] gives no value.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::beta_quantile;
/// // The uniform law: the quantile of p is p.
/// let x = beta_quantile(0.25_f64, 1.0, 1.0).unwrap();
/// assert!((x - 0.25).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// This function inverts [`beta_cdf`]. The interval functions of a fraction call it. To read
/// more, see [quantile function](https://en.wikipedia.org/wiki/Quantile_function).
///
/// # See also
///
/// [`beta_cdf`] is the distribution function; [`crate::z_from_p`] is the normal counterpart.
///
/// # References
///
/// Method: `docs/methods/beta.md#beta_quantile`.
/// The definition or the derivation is in the method section.
pub fn beta_quantile<T: Float>(p: T, a: T, b: T) -> Result<T, Error> {
    check_level("p", p)?;
    check_shape("a", a)?;
    check_shape("b", b)?;
    quantile_unchecked(p, a, b)
}

/// The quantile without the input checks (`p` in `(0, 1)`, shapes checked).
pub(crate) fn quantile_unchecked<T: Float>(p: T, a: T, b: T) -> Result<T, Error> {
    if cdf_unchecked(T::MIN_POSITIVE, a, b)? >= p {
        return Err(no_value("the quantile is below the smallest normal number"));
    }
    let mut lo = T::MIN_POSITIVE;
    let mut hi = T::ONE;
    loop {
        let mid = lo + (hi - lo) * T::HALF;
        if mid <= lo || mid >= hi {
            return Ok(hi);
        }
        if cdf_unchecked(mid, a, b)? >= p {
            hi = mid;
        } else {
            lo = mid;
        }
    }
}

#[rustfmt::skip]
#[path = "generated/beta.rs"]
mod forms;
pub use forms::*;

pub use crate::uncertain_rest::{beta_cdf_u, beta_quantile_u};
