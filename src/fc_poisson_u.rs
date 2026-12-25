// The uncertain forms (`_u` and `_propagate`) of `fc_interval`. This file is included into
// `fc_poisson.rs`.

use crate::uncertain::{
    self, Field, Measured, Propagated, Uncertain, UncertainError, Unavailable,
};

/// The uncertain form of [`fc_interval`]: `[lower, upper]`, each a [`Field`]. `n` is exact.
///
/// # Usage
///
/// Give `b`, `cl`, `step` and `mu_max` as [`Measured`]. The ends are grid points `k * step`
/// that change only where the acceptance bands change rank or coverage, so the slope is 0
/// everywhere between those seams and not defined at them. SEAM: for each input with a standard
/// deviation above 0, the plain function runs at the nominal value +/- 2 standard deviations
/// (one input at a time). An end that differs at one of these points jumps by at least one grid
/// step, which is larger than 0.01 times a standard deviation of 0, so that end is unavailable
/// with a reason and the other end is normal. An end that does not move has standard deviation 0.
/// A probe outside the range of its input is not run, and the nominal value near that edge
/// gives `near_limit`.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when both
/// ends are unavailable.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::fc_poisson::{fc_interval, fc_interval_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64| Measured::exact(v);
/// let r = fc_interval_u(3, m(1.0), m(0.9), m(0.05), m(12.0)).unwrap();
/// let plain = fc_interval(3, 1.0_f64, 0.9, 0.05, 12.0).unwrap();
/// assert_eq!(r[0].unwrap().value.to_bits(), plain[0].to_bits());
/// assert_eq!(r[0].unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// [`fc_interval_propagate`] gives the gradients.
///
/// # See also
///
/// [`fc_acceptance`].
///
/// # References
///
/// Same method as `fc_interval`; see its entry.
pub fn fc_interval_u<T: Float>(
    n: u32,
    b: Measured<T>,
    cl: Measured<T>,
    step: Measured<T>,
    mu_max: Measured<T>,
) -> Result<[Field<T>; 2], UncertainError> {
    let p = fc_interval_propagate(
        n,
        [b.value(), cl.value(), step.value(), mu_max.value()],
        [b.std_dev(), cl.std_dev(), step.std_dev(), mu_max.std_dev()],
        None,
    )?;
    uncertain::fields(p)
}

/// The lower-level form of [`fc_interval_u`]: arrays `[b, cl, step, mu_max]`, optional
/// correlation, gradients.
///
/// # Usage
///
/// Each gradient is 0 for every input, also for an exact input: the ends are piecewise constant.
/// An end that moves within 2 standard deviations of an input is `Err(Unavailable)` in the array.
///
/// # Errors
///
/// As [`fc_interval_u`], plus [`UncertainError::BadStdDev`] and [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::fc_poisson::fc_interval_propagate;
/// let p = fc_interval_propagate(3, [1.0_f64, 0.9, 0.05, 12.0], [0.0; 4], None).unwrap();
/// assert_eq!(p[1].unwrap().gradient, [0.0; 4]);
/// ```
///
/// # How it fits
///
/// [`fc_interval_u`] calls this function.
///
/// # See also
///
/// [`fc_acceptance`].
///
/// # References
///
/// Same method as `fc_interval`; see its entry.
pub fn fc_interval_propagate<T: Float>(
    n: u32,
    value: [T; 4],
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<[Result<Propagated<T, 4>, Unavailable>; 2], UncertainError> {
    let (u, _r) = uncertain::inputs(&std_dev, &["b", "cl", "step", "mu_max"], correlation)?;
    let [b, cl, step, mu_max] = value;
    let v = fc_interval(n, b, cl, step, mu_max)?;
    let x = value.map(Float::to_f64);
    let top = f64::from(MAX_MEAN);
    let warning = uncertain::near_limit("b", x[0], u[0], 0.0, top)
        .or_else(|| uncertain::near_limit("cl", x[1], u[1], 0.0, 1.0))
        .or_else(|| uncertain::near_limit("step", x[2], u[2], 0.0, f64::INFINITY))
        .or_else(|| uncertain::near_limit("mu_max", x[3], u[3], 0.0, f64::INFINITY));
    let mut moved = [false; 2];
    for (i, &ui) in u.iter().enumerate() {
        if ui > 0.0 {
            for sign in [-2.0_f64, 2.0] {
                let mut y = x;
                if let Some(yi) = y.get_mut(i) {
                    *yi += sign * ui;
                }
                let t = y.map(T::from_f64);
                if let Ok(w) = fc_interval(n, t[0], t[1], t[2], t[3]) {
                    moved[0] |= w[0] != v[0];
                    moved[1] |= w[1] != v[1];
                }
            }
        }
    }
    let make = |value: T, moved: bool| {
        if moved {
            Err(Unavailable {
                reason: "the interval end jumps within 2 std_dev of an input",
            })
        } else {
            Ok(Propagated {
                output: Uncertain {
                    value,
                    std_dev: T::ZERO,
                    warning,
                },
                gradient: [T::ZERO; 4],
            })
        }
    };
    Ok([make(v[0], moved[0]), make(v[1], moved[1])])
}
