// The uncertain forms (`_u` and `_propagate`) of `li_ma_z`. This file is included into `onoff.rs`.

use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError};

/// The uncertain form of [`li_ma_z`]. The counts are exact; `alpha` is measured.
///
/// # Usage
///
/// Give the counts and `alpha` (range above 0) as a [`Measured`]. The slope is
/// `-|d| / (alpha (1 + alpha) |Z|)` with `d = n_on - alpha n_off`; at `Z = 0` it is
/// `-sqrt(n_on + n_off) / (sqrt(alpha) (1 + alpha))`. With no counts the result is 0 for any
/// `alpha` and the slope is 0. A nominal `alpha` within 2 standard deviations of 0 gives
/// `near_limit`. The sign of `Z` changes where `d = 0`, with value and slope continuous, so there
/// is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::onoff::{li_ma_z, li_ma_z_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = li_ma_z_u(20, 30, Measured::new(0.5_f64, 0.05).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), li_ma_z(20, 30, 0.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// The uncertain form of [`li_ma_z`]; [`li_ma_z_propagate`] gives the gradient.
///
/// # See also
///
/// [`onoff_q`].
pub fn li_ma_z_u<T: Float>(
    n_on: u32,
    n_off: u32,
    alpha: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    li_ma_z_propagate(n_on, n_off, [alpha.value()], [alpha.std_dev()], None).map(|p| p.output)
}

/// The lower-level form of [`li_ma_z_u`]: arrays, optional correlation, gradient.
///
/// # Usage
///
/// The only measured input is `alpha`.
///
/// # Errors
///
/// As [`li_ma_z_u`], plus [`UncertainError::BadStdDev`] and [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::onoff::li_ma_z_propagate;
/// let p = li_ma_z_propagate(20, 30, [0.5_f64], [0.0], None).unwrap();
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # How it fits
///
/// [`li_ma_z_u`] calls this function.
///
/// # See also
///
/// [`li_ma_z_u`].
pub fn li_ma_z_propagate<T: Float>(
    n_on: u32,
    n_off: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["alpha"], correlation)?;
    let [alpha] = value;
    let z = li_ma_z(n_on, n_off, alpha)?;
    let a = alpha.to_f64();
    let warning = uncertain::near_limit("alpha", a, u[0], 0.0, f64::INFINITY);
    let (c_on, c_off) = (f64::from(n_on), f64::from(n_off));
    let zf = z.to_f64();
    let g = if n_on == 0 && n_off == 0 {
        0.0
    } else if zf.abs() < f64::MIN_POSITIVE {
        -libm::sqrt((c_on + c_off) / a) / (1.0 + a)
    } else {
        -(c_on - a * c_off).abs() / (a * (1.0 + a) * zf.abs())
    };
    uncertain::finish(z, [g], &u, r.as_ref(), warning, "the slope is not finite")
}
