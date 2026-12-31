//! Gaussian tails: the standard normal survival function and distribution function, and the
//! one-sided significance `Z` of a p-value.
//!
//! Design point P5 (`PLAN.md`). The conventions of particle physics: a p-value `p` and a
//! significance `Z` are linked by `p = 1 - Phi(Z)` (one-sided), so `Z = 5` is `p = 2.87e-7`.
//!
//! Method (the fixtures were measured with this operation order):
//!
//! 1. `normal_sf(z) = 0.5 * erfc(z * FRAC_1_SQRT_2)` and `normal_cdf(z) = 0.5 * erfc(-z *
//!    FRAC_1_SQRT_2)`, with `erfc` of libm (no cancellation in either tail).
//! 2. `z_from_p(p)`: when `p > 0.5`, `r = 1 - p` (exact) and the result is negated; else
//!    `r = p`. `r >= 0.5` (that is `p = 0.5`) gives 0. With `lr = ln r`, start at `z = sqrt(-2 lr)` (a bound from above, because
//!    `Q(z) <= exp(-z^2 / 2)`), and take Newton steps on `ln Q(z) - lr`:
//!    `q = normal_sf(z)`, `phi = exp(-((z * z) * 0.5)) * c` with `c = 1 / sqrt(TAU)`,
//!    `z_new = z + ((ln q - lr) * q) / phi`. `ln Q` is concave, so the steps fall monotonically
//!    to the root. Stop when `z_new` is not below `z` (or after 100 steps) and keep `z`.

use crate::error::{Error, check_positive, invalid};
use crate::float::Float;
use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError};

/// Tells you how likely it is to land at least `z` standard deviations above the middle of a bell
/// curve. You need it to turn a significance into a p-value.
///
/// The standard normal survival function `Q(z) = 1 - Phi(z) = erfc(z / sqrt 2) / 2`: the
/// one-sided p-value of the significance `z`.
///
/// # Usage
///
/// Use for the one-sided upper-tail probability of a Gaussian significance `z`;
/// use [`normal_cdf`] for the lower tail instead of subtracting from 1.
/// `z` is dimensionless (standard deviations), may be any real value or infinity,
/// and must not be `NaN`; positive infinity gives 0 and negative infinity gives 1.
/// Do not pass a measurement in physical units without standardizing it first.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`"z"`) when `z` is `NaN`. An infinite `z` gives 0 or 1.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::normal_sf;
/// assert_eq!(normal_sf(0.0_f64), Ok(0.5));
/// let p = normal_sf(5.0_f64).unwrap();
/// assert!((p - 2.866_515_718_791_939e-7).abs() < 1e-21);
/// ```
///
/// # How it fits
///
/// Use [`normal_cdf`] for the lower tail. Use [`z_from_p`] to go back from a p-value to a
/// significance. [`crate::p_value_from_q`] and [`crate::gross_vitells_p_global`] use this tail. To
/// read more, see [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution).
///
/// # See also
///
/// [`normal_cdf`] gives the lower tail; [`z_from_p`] inverts this upper tail.
///
/// # References
///
/// Method: `docs/methods/normal.md#normal_sf`.
/// The definition or the derivation is in the method section.
pub fn normal_sf<T: Float>(z: T) -> Result<T, Error> {
    if z.is_nan() {
        return Err(invalid("z", "must not be NaN"));
    }
    Ok(sf(z))
}

/// Tells you how likely it is to land at most `z` standard deviations above the middle of a bell
/// curve. You need it when you want the lower tail.
///
/// The standard normal distribution function `Phi(z) = erfc(-z / sqrt 2) / 2`.
///
/// # Usage
///
/// Use for the probability that a standard normal variate is at most `z`;
/// use [`normal_sf`] directly for a small upper-tail probability.
/// `z` is dimensionless (standard deviations), may be any real value or infinity,
/// and must not be `NaN`; negative infinity gives 0 and positive infinity gives 1.
/// Do not confuse this lower tail with the one-sided discovery p-value.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`"z"`) when `z` is `NaN`. An infinite `z` gives 0 or 1.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::normal_cdf;
/// assert_eq!(normal_cdf(0.0_f32), Ok(0.5));
/// let p = normal_cdf(-1.0_f64).unwrap();
/// assert!((p - 0.158_655_253_931_457_05).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// Use [`normal_sf`] for the upper tail. Use [`z_from_p`] to invert an upper-tail p-value.
/// [`crate::cls_expected_limits`] and [`crate::cls_from_q`] use this function inside. To read more,
/// see [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution).
///
/// # See also
///
/// [`normal_sf`] gives the upper tail; [`z_from_p`] inverts an upper-tail p-value.
///
/// # References
///
/// Method: `docs/methods/normal.md#normal_cdf`.
/// The definition or the derivation is in the method section.
pub fn normal_cdf<T: Float>(z: T) -> Result<T, Error> {
    if z.is_nan() {
        return Err(invalid("z", "must not be NaN"));
    }
    Ok(T::HALF * (-z * T::FRAC_1_SQRT_2).erfc())
}

/// Tells you how many standard deviations a p-value is worth. You need it to report a rare result
/// as a significance.
///
/// The one-sided significance `Z` of the p-value `p`: the solution of `Q(Z) = p`, that is
/// `Z = Phi^-1(1 - p)`. A p-value above 0.5 gives a negative `Z`.
///
/// # Usage
///
/// Use to convert a one-sided upper-tail p-value to a dimensionless significance
/// in standard deviations; use [`normal_sf`] for the reverse conversion.
/// `p` is dimensionless, finite, at least the type's smallest positive normal value,
/// and strictly below 1. Use `f64` when `p` is below `f32::MIN_POSITIVE`.
/// Neither 0 nor 1 is accepted; a two-sided p-value needs conversion first.
/// A probability above 0.5 gives a negative significance, not an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`"p"`) when `p` is not finite, below the smallest positive
/// normal value of the type, or not below 1.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::z_from_p;
/// assert_eq!(z_from_p(0.5_f64), Ok(0.0));
/// let z = z_from_p(2.866_515_718_791_939e-7_f64).unwrap();
/// assert!((z - 5.0).abs() < 1e-13);
/// ```
///
/// # How it fits
///
/// This function inverts [`normal_sf`]. [`crate::discovery_p_value`] calls it to turn a Poisson
/// p-value into a significance. Use [`crate::poisson_sf`] first when you start from a count. To
/// read more, see [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method).
///
/// # See also
///
/// [`normal_sf`] maps significance to an upper-tail p-value; [`normal_cdf`] gives the lower tail.
///
/// # References
///
/// Method: `docs/methods/normal.md#z_from_p`.
/// The definition or the derivation is in the method section.
pub fn z_from_p<T: Float>(p: T) -> Result<T, Error> {
    check_positive("p", p)?;
    if p < T::MIN_POSITIVE || p >= T::ONE {
        return Err(invalid(
            "p",
            "must be at least the smallest normal value and below 1",
        ));
    }
    let (r, negate) = if p > T::HALF {
        (T::ONE - p, true)
    } else {
        (p, false)
    };
    if r >= T::HALF {
        return Ok(T::ZERO);
    }
    let lr = r.ln();
    let c = T::ONE / T::TAU.sqrt();
    let mut z = (-(T::TWO * lr)).sqrt();
    for _ in 0..100 {
        let q = sf(z);
        let phi = (-((z * z) * T::HALF)).exp() * c;
        let z_new = z + ((q.ln() - lr) * q) / phi;
        if z_new < z {
            z = z_new;
        } else {
            break;
        }
    }
    Ok(if negate { -z } else { z })
}

/// The standard normal density in `f64`.
pub(crate) fn pdf64(z: f64) -> f64 {
    libm::exp(-0.5 * z * z) / libm::sqrt(core::f64::consts::TAU)
}

/// Shared part of the tail `_propagate` forms: `slope` is -1 for the upper tail, +1 for the lower.
fn tail_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
    plain: fn(T) -> Result<T, Error>,
    slope: f64,
) -> Result<Propagated<T, 1>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["z"], correlation)?;
    let [z] = value;
    let v = plain(z)?;
    let g = [slope * pdf64(z.to_f64())];
    uncertain::finish(v, g, &u, r.as_ref(), None, "the slope is not finite")
}

/// Tells you how a tail probability moves when `z` is uncertain, for the upper tail
/// [`normal_sf`].
///
/// The value is the plain result. The standard deviation is `phi(z)` times that of `z`, where
/// `phi` is the standard normal density (the slope of the tail is `-phi(z)`).
///
/// # Usage
///
/// Give `z` as a [`Measured`] (value and standard deviation, both in standard deviations of the
/// normal). There is no range limit for `z`, so there is no warning. An exact `z` gives
/// standard deviation 0.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails (`z` is `NaN`).
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::normal::{normal_sf, normal_sf_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = normal_sf_u(Measured::new(2.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), normal_sf(2.0_f64).unwrap().to_bits());
/// assert!((r.std_dev - 0.005_399_096_651_318_806).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// This is the uncertain form of [`normal_sf`]; [`normal_sf_propagate`] gives the gradient too.
///
/// # See also
///
/// [`normal_cdf_u`] for the lower tail; [`z_from_p_u`] for the inverse.
///
/// # References
///
/// Same method as `normal_sf`; see its entry.
pub fn normal_sf_u<T: Float>(z: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    normal_sf_propagate([z.value()], [z.std_dev()], None).map(|p| p.output)
}

/// The lower-tail form of [`normal_sf_u`], for [`normal_cdf`]. The slope is `+phi(z)`.
///
/// # Usage
///
/// Give `z` as a [`Measured`]. There is no range limit for `z`, so there is no warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails (`z` is `NaN`).
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::normal::{normal_cdf, normal_cdf_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = normal_cdf_u(Measured::new(0.0_f64, 1.0).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), normal_cdf(0.0_f64).unwrap().to_bits());
/// assert!((r.std_dev - 0.398_942_280_401_432_7).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// This is the uncertain form of [`normal_cdf`]; [`normal_cdf_propagate`] gives the gradient too.
///
/// # See also
///
/// [`normal_sf_u`] for the upper tail.
///
/// # References
///
/// Same method as `normal_cdf`; see its entry.
pub fn normal_cdf_u<T: Float>(z: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    normal_cdf_propagate([z.value()], [z.std_dev()], None).map(|p| p.output)
}

/// The lower-level form of [`normal_sf_u`]: arrays of value and standard deviation, an optional
/// correlation matrix, and the full gradient in the result.
///
/// # Usage
///
/// The gradient holds the partial derivative `-phi(z)`, also when `z` is exact.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`] for a bad standard deviation, [`UncertainError::BadCorrelation`]
/// for a bad matrix, [`UncertainError::Plain`] when the plain call fails.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::normal::normal_sf_propagate;
/// let p = normal_sf_propagate([0.0_f64], [0.0], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!((p.gradient[0] + 0.398_942_280_401_432_7).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`normal_sf_u`] calls this function.
///
/// # See also
///
/// [`normal_cdf_propagate`] for the lower tail.
///
/// # References
///
/// Same method as `normal_sf`; see its entry.
pub fn normal_sf_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    tail_propagate::<T>(value, std_dev, correlation, normal_sf::<T>, -1.0)
}

/// The lower-level form of [`normal_cdf_u`]: the gradient is `+phi(z)`.
///
/// # Usage
///
/// Same inputs as [`normal_sf_propagate`].
///
/// # Errors
///
/// Same errors as [`normal_sf_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::normal::normal_cdf_propagate;
/// let p = normal_cdf_propagate([0.0_f64], [1.0], None).unwrap();
/// assert!((p.gradient[0] - 0.398_942_280_401_432_7).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`normal_cdf_u`] calls this function.
///
/// # See also
///
/// [`normal_sf_propagate`] for the upper tail.
///
/// # References
///
/// Same method as `normal_cdf`; see its entry.
pub fn normal_cdf_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    tail_propagate::<T>(value, std_dev, correlation, normal_cdf::<T>, 1.0)
}

/// The uncertain form of [`z_from_p`].
///
/// The slope is `-1 / phi(z)`. It is infinite only at the edges `p = 0` and `p = 1`, which are
/// outside the range. A nominal `p` inside the range with `p` +/- 2 standard deviations outside
/// `[MIN_POSITIVE, 1)` gives the result with the `near_limit` warning for `p`.
///
/// # Usage
///
/// Give `p` as a [`Measured`] (dimensionless). The result is in standard deviations. When the
/// standard deviation would be infinite (a huge slope times the standard deviation), the call
/// gives an error and never an infinite number.
///
/// # Errors
///
/// [`UncertainError::Plain`] when `p` is outside the range of the plain call;
/// [`UncertainError::Unavailable`] when the result has no finite standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::normal::z_from_p_u;
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = z_from_p_u(Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, 0.0);
/// assert!((r.std_dev - 0.025_066_282_746_310_002).abs() < 1e-15);
/// assert!(r.warning.is_none());
/// ```
///
/// # How it fits
///
/// This is the uncertain form of [`z_from_p`]; [`z_from_p_propagate`] gives the gradient too.
///
/// # See also
///
/// [`normal_sf_u`] maps `z` back to a p-value.
///
/// # References
///
/// Same method as `z_from_p`; see its entry.
pub fn z_from_p_u<T: Float>(p: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    z_from_p_propagate([p.value()], [p.std_dev()], None).map(|r| r.output)
}

/// The lower-level form of [`z_from_p_u`]: arrays, optional correlation matrix, full gradient.
///
/// # Usage
///
/// The gradient is `-1 / phi(z)`, also for an exact `p`.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`]
/// and [`UncertainError::Unavailable`] as for [`z_from_p_u`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::normal::z_from_p_propagate;
/// let r = z_from_p_propagate([0.5_f64], [0.0], None).unwrap();
/// assert!((r.gradient[0] + 2.506_628_274_631_000_5).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`z_from_p_u`] calls this function.
///
/// # See also
///
/// [`normal_sf_propagate`] for the forward map.
///
/// # References
///
/// Same method as `z_from_p`; see its entry.
pub fn z_from_p_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["p"], correlation)?;
    let [p] = value;
    let z = z_from_p(p)?;
    let g = [-1.0 / pdf64(z.to_f64())];
    let sd = u.first().copied().unwrap_or(0.0);
    let warning = uncertain::near_limit("p", p.to_f64(), sd, T::MIN_POSITIVE.to_f64(), 1.0);
    uncertain::finish(z, g, &u, r.as_ref(), warning, "the slope is not finite")
}

/// `Q(z)` without the input check (crate-internal).
pub(crate) fn sf<T: Float>(z: T) -> T {
    T::HALF * (z * T::FRAC_1_SQRT_2).erfc()
}

#[rustfmt::skip]
#[path = "generated/normal.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{normal_cdf, normal_sf, z_from_p};
    use crate::{Error, Float};

    fn close<T: Float>(a: T, b: T, rel: f64) -> bool {
        Float::abs(a.to_f64() - b.to_f64()) <= rel * Float::abs(b.to_f64())
    }

    #[test]
    fn symmetry_and_round_trip() {
        for z in [-1.5_f64, -0.25, 0.0, 0.25, 1.5, 6.0, 30.0] {
            let p = normal_sf(z).unwrap();
            let c = normal_cdf(-z).unwrap();
            assert_eq!(p.to_bits(), c.to_bits());
            assert!(close(z_from_p(p).unwrap(), z, 1e-13));
        }
        let p = normal_sf(3.0_f32).unwrap();
        assert!(close(z_from_p(p).unwrap(), 3.0, 1e-5));
    }

    #[test]
    fn input_rules() {
        assert!(matches!(
            normal_sf(f64::NAN),
            Err(Error::InvalidInput { name: "z", .. })
        ));
        assert_eq!(normal_sf(f64::INFINITY), Ok(0.0));
        assert_eq!(normal_cdf(f32::INFINITY), Ok(1.0));
        for bad in [0.0_f64, 1.0, 1e-310, -0.5, f64::NAN] {
            assert!(matches!(
                z_from_p(bad),
                Err(Error::InvalidInput { name: "p", .. })
            ));
        }
    }
}
