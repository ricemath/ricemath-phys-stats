// The uncertain forms (`_u` and `_propagate`) of `li_ma_z`. This file is included into `onoff.rs`.

use crate::uncertain::{
    self, Measured, Propagated, Uncertain, UncertainError, Warning, WarningKind,
};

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
///
/// # References
///
/// Same method as `li_ma_z`; see its entry.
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
///
/// # References
///
/// Same method as `li_ma_z`; see its entry.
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

/// The slope `[db/dtau, db/ds]` of the profiled background; `side_a` picks the root side of
/// the `n_off = 0` seam `(1 + tau) s = N` (side A: `b = N / (1 + tau) - s`, side B: `b = 0`).
fn b_slopes(n_on: u32, n_off: u32, tau: f64, s: f64, b: f64, side_a: bool) -> [f64; 2] {
    let nn = f64::from(n_on) + f64::from(n_off);
    let u = 1.0 + tau;
    if n_off == 0 {
        return if side_a && nn > 0.0 {
            [-nn / (u * u), -1.0]
        } else {
            [0.0, 0.0]
        };
    }
    let fb = 2.0 * u * b + u * s - nn;
    [-(b * b + s * b) / fb, (f64::from(n_off) - u * b) / fb]
}

/// The slope of one deviance term `e h(n / e - 1)` with respect to `e`.
fn term_slope(n: u32, e: f64) -> f64 {
    if n == 0 { 1.0 } else { 1.0 - f64::from(n) / e }
}

/// The gradient `[d/dtau, d/ds]` of `onoff_profile_b` (`q` false) or `onoff_q` (`q` true) and
/// whether a seam is near. At the seam of `n_off = 0` the value is continuous (step 0), so a
/// corner: the side with the larger standard deviation gives the gradient.
fn onoff_gradient(
    q: bool,
    c: (u32, u32),
    x: [f64; 2],
    u: &[f64; 2],
    r: Option<&[[f64; 2]; 2]>,
) -> ([f64; 2], bool) {
    let (n_on, n_off) = c;
    let [tau, s] = x;
    let bf = onoff_profile_b(n_on, n_off, tau, s).unwrap_or(0.0);
    let grad = |side_a: bool| {
        let [bt, bs] = b_slopes(n_on, n_off, tau, s, bf, side_a);
        if q {
            let d1 = term_slope(n_on, s + bf);
            let d2 = term_slope(n_off, tau * bf);
            [
                2.0 * (d1 * bt + d2 * (bf + tau * bt)),
                2.0 * (d1 * (1.0 + bs) + d2 * tau * bs),
            ]
        } else {
            [bt, bs]
        }
    };
    let bq = (1.0 + tau) * s - (f64::from(n_on) + f64::from(n_off));
    if n_off != 0 {
        return (grad(true), false);
    }
    let sq = uncertain::std_dev_of(&[s, 1.0 + tau], u, r);
    let (ga, gb) = (grad(true), grad(false));
    if sq == 0.0 || bq.abs() > 2.0 * sq {
        return (if bq <= 0.0 { ga } else { gb }, false);
    }
    let (sa, sb) = (uncertain::std_dev_of(&ga, u, r), uncertain::std_dev_of(&gb, u, r));
    (if sa >= sb { ga } else { gb }, true)
}

fn onoff_finish<T: Float>(
    q: bool,
    c: (u32, u32),
    v: T,
    value: [T; 2],
    std_dev: &[T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (u, r) = uncertain::inputs(std_dev, &["tau", "s"], correlation)?;
    let x = [value[0].to_f64(), value[1].to_f64()];
    let (g, seam) = onoff_gradient(q, c, x, &u, r.as_ref());
    let mut warning = uncertain::near_limit("tau", x[0], u[0], 0.0, f64::INFINITY)
        .or_else(|| uncertain::near_limit("s", x[1], u[1], 0.0, f64::INFINITY));
    if seam && warning.is_none() {
        warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "s",
        });
    }
    uncertain::finish(v, g, &u, r.as_ref(), warning, "the slope is not finite")
}

/// The uncertain form of [`onoff_profile_b`]. The counts are exact; `tau` and `s` are measured.
///
/// # Usage
///
/// Give `tau` (above 0) and `s` (at least 0) as [`Measured`]. The slopes are
/// `db/ds = (n_off - (1 + tau) b) / (2 (1 + tau) b + (1 + tau) s - N)` and
/// `db/dtau = -(b^2 + s b) / (2 (1 + tau) b + (1 + tau) s - N)`, the implicit derivative of the
/// quadratic. With `n_off = 0` the root is `max(N / (1 + tau) - s, 0)`: a corner (value
/// continuous, slope -1 then 0) where `(1 + tau) s = N`; within 2 standard deviations of it the
/// result has `near_limit` and the side with the larger standard deviation. A nominal `tau` or
/// `s` within 2 standard deviations of 0 gives `near_limit`.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::onoff::{onoff_profile_b, onoff_profile_b_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let (t, s) = (Measured::new(2.0_f64, 0.1).unwrap(), Measured::new(3.0_f64, 0.5).unwrap());
/// let r = onoff_profile_b_u(10, 20, t, s).unwrap();
/// assert_eq!(r.value.to_bits(), onoff_profile_b(10, 20, 2.0_f64, 3.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`onoff_profile_b_propagate`] gives the gradient; [`onoff_q_u`] builds on this background.
///
/// # See also
///
/// [`onoff_q_u`].
///
/// # References
///
/// Same method as `onoff_profile_b`; see its entry.
pub fn onoff_profile_b_u<T: Float>(
    n_on: u32,
    n_off: u32,
    tau: Measured<T>,
    s: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    onoff_profile_b_propagate(
        n_on,
        n_off,
        [tau.value(), s.value()],
        [tau.std_dev(), s.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`onoff_profile_b_u`]: arrays `[tau, s]`, optional correlation, gradient.
///
/// # Usage
///
/// The gradient is `[db/dtau, db/ds]`, also when an input is exact.
///
/// # Errors
///
/// As [`onoff_profile_b_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::onoff::onoff_profile_b_propagate;
/// let p = onoff_profile_b_propagate(10, 20, [2.0_f64, 3.0], [0.0, 0.0], None).unwrap();
/// assert!(p.gradient[0] < 0.0 && p.gradient[1] < 0.0);
/// ```
///
/// # How it fits
///
/// [`onoff_profile_b_u`] calls this function.
///
/// # See also
///
/// [`onoff_q_propagate`].
///
/// # References
///
/// Same method as `onoff_profile_b`; see its entry.
pub fn onoff_profile_b_propagate<T: Float>(
    n_on: u32,
    n_off: u32,
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [tau, s] = value;
    let v = onoff_profile_b(n_on, n_off, tau, s)?;
    onoff_finish(false, (n_on, n_off), v, value, &std_dev, correlation)
}

/// The uncertain form of [`onoff_q`]. The counts are exact; `tau` and `s` are measured.
///
/// # Usage
///
/// Give `tau` (above 0) and `s` (at least 0) as [`Measured`]. The slope is the chain rule through
/// the profiled background: `dq = 2 (1 - n_on / e1) d(e1) + 2 (1 - n_off / e2) d(e2)` with
/// `e1 = s + b`, `e2 = tau b` (a zero count gives the factor 1). The seam of
/// [`onoff_profile_b_u`] (`n_off = 0`) is a corner here too. A nominal `tau` or `s` within 2
/// standard deviations of 0 gives `near_limit`.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::onoff::{onoff_q, onoff_q_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let (t, s) = (Measured::new(2.0_f64, 0.1).unwrap(), Measured::new(3.0_f64, 0.5).unwrap());
/// let r = onoff_q_u(10, 20, t, s).unwrap();
/// assert_eq!(r.value.to_bits(), onoff_q(10, 20, 2.0_f64, 3.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`onoff_q_propagate`] gives the gradient.
///
/// # See also
///
/// [`onoff_profile_b_u`].
///
/// # References
///
/// Same method as `onoff_q`; see its entry.
pub fn onoff_q_u<T: Float>(
    n_on: u32,
    n_off: u32,
    tau: Measured<T>,
    s: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    onoff_q_propagate(
        n_on,
        n_off,
        [tau.value(), s.value()],
        [tau.std_dev(), s.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`onoff_q_u`]: arrays `[tau, s]`, optional correlation, gradient.
///
/// # Usage
///
/// The gradient is `[dq/dtau, dq/ds]`, also when an input is exact.
///
/// # Errors
///
/// As [`onoff_q_u`], plus [`UncertainError::BadStdDev`] and [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::onoff::onoff_q_propagate;
/// let p = onoff_q_propagate(10, 20, [2.0_f64, 3.0], [0.0, 0.0], None).unwrap();
/// assert!(p.gradient[1] != 0.0);
/// ```
///
/// # How it fits
///
/// [`onoff_q_u`] calls this function.
///
/// # See also
///
/// [`onoff_profile_b_propagate`].
///
/// # References
///
/// Same method as `onoff_q`; see its entry.
pub fn onoff_q_propagate<T: Float>(
    n_on: u32,
    n_off: u32,
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [tau, s] = value;
    let v = onoff_q(n_on, n_off, tau, s)?;
    onoff_finish(true, (n_on, n_off), v, value, &std_dev, correlation)
}
