// The uncertain forms (`_u` and `_propagate`) of the functions of `lee.rs`. This file is included
// into `lee.rs`.

use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError};

const NO_SLOPE: &str = "the slope is not finite (square root at q = 0)";

/// The slopes of the global p-value `G` and of `T = G / p_local` for `[q, n_ref, q_ref]`, in
/// `f64`. The slope with respect to `q` is infinite at `q = 0` (a square root).
fn lee_slopes(trials: bool, q: f64, n: f64, qr: f64) -> [f64; 3] {
    let e = libm::exp(-(q - qr) * 0.5);
    let z = libm::sqrt(q);
    let dp = -crate::normal::pdf64(z) / (2.0 * z);
    let p = sf::<f64>(z);
    let gv = p + n * e;
    let dg = [dp - 0.5 * n * e, e, 0.5 * n * e];
    if trials {
        [
            dg[0] / p - gv * dp / (p * p),
            dg[1] / p,
            dg[2] / p,
        ]
    } else {
        dg
    }
}

fn lee_propagate<T: Float>(
    trials: bool,
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["q", "n_ref", "q_ref"], correlation)?;
    let [q, n, qr] = value;
    let v = if trials {
        trials_factor(q, n, qr)?
    } else {
        gross_vitells_p_global(q, n, qr)?
    };
    let (qf, nf, rf) = (q.to_f64(), n.to_f64(), qr.to_f64());
    let warning = uncertain::near_limit("q", qf, u[0], 0.0, f64::INFINITY)
        .or_else(|| uncertain::near_limit("n_ref", nf, u[1], 0.0, f64::INFINITY))
        .or_else(|| uncertain::near_limit("q_ref", rf, u[2], 0.0, f64::INFINITY));
    let g = lee_slopes(trials, qf, nf, rf);
    uncertain::finish_masked(v, g, &u, r.as_ref(), warning, NO_SLOPE, mask)
}

/// The uncertain form of [`gross_vitells_p_global`].
///
/// # Usage
///
/// Give `q`, `n_ref` and `q_ref` as [`Measured`]. The slopes are `-phi(sqrt q) / (2 sqrt q) -
/// n_ref E / 2`, `E` and `n_ref E / 2` with `E = exp(-(q - q_ref) / 2)`. Each input has the range
/// `[0, inf)`; a nominal value within 2 standard deviations of 0 gives `near_limit`. The slope
/// for `q` is infinite at `q = 0`: with `q` exact the call gives standard deviation 0 there, with
/// a `q` standard deviation above 0 it gives an error. There is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when a
/// used slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::lee::{gross_vitells_p_global, gross_vitells_p_global_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = gross_vitells_p_global_u(
///     Measured::new(9.0_f64, 0.5).unwrap(),
///     Measured::exact(2.0),
///     Measured::exact(1.0),
/// )
/// .unwrap();
/// assert_eq!(r.value.to_bits(), gross_vitells_p_global(9.0_f64, 2.0, 1.0).unwrap().to_bits());
/// ```
///
/// # How it fits
///
/// The uncertain form of [`gross_vitells_p_global`]; [`gross_vitells_p_global_propagate`] gives
/// the gradient.
///
/// # See also
///
/// [`trials_factor_u`], [`sidak_p_global_u`].
///
/// # References
///
/// Same method as `gross_vitells_p_global`; see its entry.
pub fn gross_vitells_p_global_u<T: Float>(
    q: Measured<T>,
    n_ref: Measured<T>,
    q_ref: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    lee_propagate(
        false,
        [q.value(), n_ref.value(), q_ref.value()],
        [q.std_dev(), n_ref.std_dev(), q_ref.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`gross_vitells_p_global_u`]: arrays, optional correlation, gradient.
///
/// # Usage
///
/// The order is `[q, n_ref, q_ref]`. Every slope must be finite, also for exact inputs.
///
/// # Errors
///
/// As [`gross_vitells_p_global_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::lee::gross_vitells_p_global_propagate;
/// let p = gross_vitells_p_global_propagate([9.0_f64, 2.0, 1.0], [0.0; 3], None).unwrap();
/// assert!(p.gradient[1] > 0.0);
/// ```
///
/// # How it fits
///
/// [`gross_vitells_p_global_u`] uses the same slopes.
///
/// # See also
///
/// [`trials_factor_propagate`].
///
/// # References
///
/// Same method as `gross_vitells_p_global`; see its entry.
pub fn gross_vitells_p_global_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    lee_propagate(false, value, std_dev, correlation, false)
}

/// The uncertain form of [`trials_factor`].
///
/// # Usage
///
/// Same inputs, ranges, warnings and `q = 0` rule as [`gross_vitells_p_global_u`]. The slope is
/// that of `G / p_local`. There is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when a
/// used slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::lee::{trials_factor, trials_factor_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, 0.1).unwrap();
/// let r = trials_factor_u(m(9.0), m(2.0), m(1.0)).unwrap();
/// assert_eq!(r.value.to_bits(), trials_factor(9.0_f64, 2.0, 1.0).unwrap().to_bits());
/// ```
///
/// # How it fits
///
/// The uncertain form of [`trials_factor`]; [`trials_factor_propagate`] gives the gradient.
///
/// # See also
///
/// [`gross_vitells_p_global_u`].
///
/// # References
///
/// Same method as `trials_factor`; see its entry.
pub fn trials_factor_u<T: Float>(
    q: Measured<T>,
    n_ref: Measured<T>,
    q_ref: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    lee_propagate(
        true,
        [q.value(), n_ref.value(), q_ref.value()],
        [q.std_dev(), n_ref.std_dev(), q_ref.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`trials_factor_u`]: arrays, optional correlation, gradient.
///
/// # Usage
///
/// The order is `[q, n_ref, q_ref]`. Every slope must be finite, also for exact inputs.
///
/// # Errors
///
/// As [`trials_factor_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::lee::trials_factor_propagate;
/// let p = trials_factor_propagate([9.0_f64, 2.0, 1.0], [0.0; 3], None).unwrap();
/// assert!(p.gradient[2] > 0.0);
/// ```
///
/// # How it fits
///
/// [`trials_factor_u`] uses the same slopes.
///
/// # See also
///
/// [`gross_vitells_p_global_propagate`].
///
/// # References
///
/// Same method as `trials_factor`; see its entry.
pub fn trials_factor_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    lee_propagate(true, value, std_dev, correlation, false)
}

/// The uncertain form of [`sidak_p_global`].
///
/// # Usage
///
/// Give `p_local` (range `[0, 1]`) and `trials` (range `[1, inf)`) as [`Measured`]. The slopes are
/// `N (1 - p)^(N - 1)` and `-ln(1 - p) (1 - p)^N`. A nominal value within 2 standard deviations
/// of a limit gives `near_limit` for that input. There is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::lee::{sidak_p_global, sidak_p_global_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let r = sidak_p_global_u(Measured::new(0.01_f64, 0.001).unwrap(), Measured::exact(10.0)).unwrap();
/// assert_eq!(r.value.to_bits(), sidak_p_global(0.01_f64, 10.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// The uncertain form of [`sidak_p_global`]; [`sidak_p_global_propagate`] gives the gradient.
///
/// # See also
///
/// [`gross_vitells_p_global_u`].
///
/// # References
///
/// Same method as `sidak_p_global`; see its entry.
pub fn sidak_p_global_u<T: Float>(
    p_local: Measured<T>,
    trials: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    sidak_p_global_propagate(
        [p_local.value(), trials.value()],
        [p_local.std_dev(), trials.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`sidak_p_global_u`]: arrays, optional correlation, gradient.
///
/// # Usage
///
/// The order is `[p_local, trials]`.
///
/// # Errors
///
/// As [`sidak_p_global_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::lee::sidak_p_global_propagate;
/// let p = sidak_p_global_propagate([0.0_f64, 5.0], [0.0; 2], None).unwrap();
/// assert_eq!(p.gradient[0], 5.0);
/// ```
///
/// # How it fits
///
/// [`sidak_p_global_u`] calls this function.
///
/// # See also
///
/// [`trials_factor_propagate`].
///
/// # References
///
/// Same method as `sidak_p_global`; see its entry.
pub fn sidak_p_global_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["p_local", "trials"], correlation)?;
    let [p, n] = value;
    let v = sidak_p_global(p, n)?;
    let (pf, nf) = (p.to_f64(), n.to_f64());
    let warning = uncertain::near_limit("p_local", pf, u[0], 0.0, 1.0)
        .or_else(|| uncertain::near_limit("trials", nf, u[1], 1.0, f64::INFINITY));
    let l = libm::log1p(-pf);
    let g = if pf >= 1.0 {
        [if nf <= 1.0 { 1.0 } else { 0.0 }, 0.0]
    } else {
        [
            nf * libm::exp((nf - 1.0) * l),
            -l * libm::exp(nf * l),
        ]
    };
    uncertain::finish(v, g, &u, r.as_ref(), warning, "the slope is not finite")
}
