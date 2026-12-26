// The uncertain forms (`_u` and `_propagate`) of `discovery_p_value` and `lr_discovery_z`.
// This file is included into `counting.rs`.

use crate::error::MAX_MEAN;
use crate::poisson::pmf;
use crate::uncertain::{
    self, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError,
};

const TOP: f64 = MAX_MEAN as f64;

/// The uncertain form of [`discovery_p_value`]: `[p, z]`, each a [`Field`]. `n` is exact.
///
/// # Usage
///
/// Give `b` (in `(0, 10^7]`) as a [`Measured`]. The slope of `p = P(N >= n; b)` is `P(n - 1; b)`;
/// the slope of `z` follows from `z = Q^-1(p)`: `-P(n - 1; b) / phi(z)`. A nominal `b` within 2
/// standard deviations of 0 or of `10^7` gives `near_limit`. There is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when no
/// output has a finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::counting::{discovery_p_value, discovery_p_value_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = discovery_p_value_u(12, Measured::new(4.0_f64, 0.4).unwrap()).unwrap();
/// assert_eq!(r[0].unwrap().value.to_bits(), discovery_p_value(12, 4.0_f64).unwrap()[0].to_bits());
/// ```
///
/// # How it fits
///
/// [`discovery_p_value_propagate`] gives the gradients.
///
/// # See also
///
/// [`lr_discovery_z_u`].
///
/// # References
///
/// Same method as `discovery_p_value`; see its entry.
pub fn discovery_p_value_u<T: Float>(
    n: u32,
    b: Measured<T>,
) -> Result<[Field<T>; 2], UncertainError> {
    let p = discovery_p_value_propagate(n, [b.value()], [b.std_dev()], None)?;
    uncertain::fields(p)
}

/// The lower-level form of [`discovery_p_value_u`]: arrays `[b]`, optional correlation, gradients.
///
/// # Usage
///
/// Each gradient is `[d/db]`, also when `b` is exact.
///
/// # Errors
///
/// As [`discovery_p_value_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::counting::discovery_p_value_propagate;
/// let p = discovery_p_value_propagate(12, [4.0_f64], [0.0], None).unwrap();
/// assert!(p[0].unwrap().gradient[0] > 0.0 && p[1].unwrap().gradient[0] < 0.0);
/// ```
///
/// # How it fits
///
/// [`discovery_p_value_u`] calls this function.
///
/// # See also
///
/// [`lr_discovery_z_propagate`].
///
/// # References
///
/// Same method as `discovery_p_value`; see its entry.
pub fn discovery_p_value_propagate<T: Float>(
    n: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<[Result<Propagated<T, 1>, Unavailable>; 2], UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["b"], correlation)?;
    let [b] = value;
    let v = discovery_p_value(n, b)?;
    let bf = b.to_f64();
    let gp = n.checked_sub(1).map_or(0.0, |k| pmf(k, bf));
    let zf = v[1].to_f64();
    let phi = libm::exp(-0.5 * zf * zf) / libm::sqrt(2.0 * core::f64::consts::PI);
    let w = uncertain::near_limit("b", bf, u[0], 0.0, TOP);
    let why = "the slope is not finite";
    Ok([
        uncertain::out(v[0], [gp], &u, r.as_ref(), w, why),
        uncertain::out(v[1], [-gp / phi], &u, r.as_ref(), w, why),
    ])
}

/// The uncertain form of [`lr_discovery_z`]. `n` is exact; `b` is measured.
///
/// # Usage
///
/// Give `b` (in `(0, 10^7]`) as a [`Measured`]. With `T = 2 (n ln(n / b) - n + b)` the slope is
/// `-|n - b| / (b |z|)`; at `z = 0` (`n = b`) it is `-1 / sqrt(b)` and for `n = 0` it is
/// `-1 / sqrt(2 b)`. The sign change of `z` at `n = b` keeps value and slope continuous, so there
/// is no seam. A nominal `b` within 2 standard deviations of 0 or of `10^7` gives `near_limit`.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::counting::{lr_discovery_z, lr_discovery_z_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = lr_discovery_z_u(12, Measured::new(4.0_f64, 0.4).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), lr_discovery_z(12, 4.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`lr_discovery_z_propagate`] gives the gradient.
///
/// # See also
///
/// [`discovery_p_value_u`].
///
/// # References
///
/// Same method as `lr_discovery_z`; see its entry.
pub fn lr_discovery_z_u<T: Float>(n: u32, b: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    lr_discovery_z_propagate(n, [b.value()], [b.std_dev()], None).map(|p| p.output)
}

/// The lower-level form of [`lr_discovery_z_u`]: arrays `[b]`, optional correlation, gradient.
///
/// # Usage
///
/// The gradient is `[dz/db]`, also when `b` is exact.
///
/// # Errors
///
/// As [`lr_discovery_z_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::counting::lr_discovery_z_propagate;
/// let p = lr_discovery_z_propagate(12, [4.0_f64], [0.0], None).unwrap();
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # How it fits
///
/// [`lr_discovery_z_u`] calls this function.
///
/// # See also
///
/// [`discovery_p_value_propagate`].
///
/// # References
///
/// Same method as `lr_discovery_z`; see its entry.
pub fn lr_discovery_z_propagate<T: Float>(
    n: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["b"], correlation)?;
    let [b] = value;
    let z = lr_discovery_z(n, b)?;
    let (bf, zf) = (b.to_f64(), z.to_f64());
    let g = if n == 0 {
        -1.0 / libm::sqrt(2.0 * bf)
    } else if zf == 0.0 {
        -1.0 / libm::sqrt(bf)
    } else {
        -(f64::from(n) - bf).abs() / (bf * zf.abs())
    };
    let w = uncertain::near_limit("b", bf, u[0], 0.0, TOP);
    uncertain::finish(z, [g], &u, r.as_ref(), w, "the slope is not finite")
}
