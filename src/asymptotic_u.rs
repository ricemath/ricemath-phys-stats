// The uncertain forms (`_u` and `_propagate`) of the functions of `asymptotic.rs`. This file is
// included into `asymptotic.rs`. Derivatives are written out from the formulas of the module
// header and calculated in `f64`; the value is always the plain result.

use crate::uncertain::{
    self, Field, Measured, Propagated, Uncertain, UncertainError, Unavailable, Warning, WarningKind,
};

const NO_SLOPE: &str = "the slope is not finite";
const FRAC_1_SQRT_2PI: f64 = 0.398_942_280_401_432_7;

/// One output of a two-output function: the propagated value or the reason.
type PairOut<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

fn phi(z: f64) -> f64 {
    FRAC_1_SQRT_2PI * libm::exp(-0.5 * z * z)
}

fn sf64(z: f64) -> f64 {
    0.5 * libm::erfc(z * core::f64::consts::FRAC_1_SQRT_2)
}

fn cdf64(z: f64) -> f64 {
    0.5 * libm::erfc(-z * core::f64::consts::FRAC_1_SQRT_2)
}

/// Splits a `finish_masked` result: an unavailable output stays an output, other errors stop.
fn field<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
) -> Result<PairOut<T, N>, UncertainError> {
    match r {
        Ok(p) => Ok(Ok(p)),
        Err(UncertainError::Unavailable(u)) => Ok(Err(u)),
        Err(e) => Err(e),
    }
}

/// The `_u` view of two outputs: no output left gives an error.
fn to_fields<T: Float, const N: usize>(
    r: [PairOut<T, N>; 2],
) -> Result<[Field<T>; 2], UncertainError> {
    let [a, b] = r;
    match (a, b) {
        (Err(u), Err(_)) => Err(UncertainError::Unavailable(u)),
        (a, b) => Ok([a.map(|p| p.output), b.map(|p| p.output)]),
    }
}

/// Chooses, near a seam, the gradient of the side with the largest standard deviation. A side
/// whose gradient is not finite is never mixed in: the own side then stays.
fn pick<const N: usize>(
    own: [f64; N],
    other: [f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> [f64; N] {
    if !own.iter().chain(other.iter()).all(|x| x.is_finite()) {
        return own;
    }
    if uncertain::std_dev_of(&other, u, r) > uncertain::std_dev_of(&own, u, r) {
        other
    } else {
        own
    }
}

fn p_value_from_q_impl<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
    mask: bool,
) -> Result<[PairOut<T, 1>; 2], UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["q"], correlation)?;
    let [q] = value;
    let [p, z] = p_value_from_q(q)?;
    let qf = q.to_f64();
    let warning = uncertain::near_limit("q", qf, u[0], 0.0, f64::INFINITY);
    let zf = z.to_f64();
    let dz = if qf == 0.0 {
        f64::INFINITY
    } else {
        0.5 / libm::sqrt(qf)
    };
    let dp = if qf == 0.0 {
        f64::NEG_INFINITY
    } else {
        -phi(zf) * dz
    };
    Ok([
        field(uncertain::finish_masked(
            p,
            [dp],
            &u,
            r.as_ref(),
            warning,
            NO_SLOPE,
            mask,
        ))?,
        field(uncertain::finish_masked(
            z,
            [dz],
            &u,
            r.as_ref(),
            warning,
            NO_SLOPE,
            mask,
        ))?,
    ])
}

/// The uncertain form of [`p_value_from_q`]: the outputs `[p, z]` as [`Field`]s.
///
/// # Usage
///
/// Give `q` as [`Measured`]. The values have the bits of the plain result. The slopes are
/// `dz/dq = 1 / (2 sqrt(q))` and `dp/dq = -phi(z) dz/dq`. At `q = 0` there is no finite slope:
/// with `std_dev > 0` both outputs are unavailable and the call gives an error; with an exact `q`
/// the `std_dev` is 0. A nominal `q` inside the range within 2 standard deviations of 0 gives the
/// `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when no
/// output is left.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::{p_value_from_q, p_value_from_q_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let q = Measured::new(4.0_f64, 0.1).unwrap();
/// let [p, z] = p_value_from_q_u(q).unwrap();
/// let plain = p_value_from_q(4.0_f64).unwrap();
/// assert_eq!(p.unwrap().value.to_bits(), plain[0].to_bits());
/// assert!((z.unwrap().std_dev - 0.025).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// The uncertain form of [`p_value_from_q`]; [`p_value_from_q_propagate`] gives the gradient.
///
/// # See also
///
/// [`p_value_q_tilde_u`].
///
/// # References
///
/// Same method as `p_value_from_q`; see its entry.
pub fn p_value_from_q_u<T: Float>(q: Measured<T>) -> Result<[Field<T>; 2], UncertainError> {
    to_fields(p_value_from_q_impl([q.value()], [q.std_dev()], None, true)?)
}

/// The lower-level form of [`p_value_from_q_u`]: arrays, optional correlation, gradient.
///
/// # Usage
///
/// The input order is `[q]`. The outputs are `[p, z]`. The gradient is promised, so at `q = 0`
/// both outputs are unavailable, also for an exact `q`.
///
/// # Errors
///
/// [`UncertainError::Plain`], [`UncertainError::BadStdDev`] and [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::p_value_from_q_propagate;
/// let [_, z] = p_value_from_q_propagate([4.0_f64], [0.0], None).unwrap();
/// assert!((z.unwrap().gradient[0] - 0.25).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`p_value_from_q_u`] gives the same through a simpler call.
///
/// # See also
///
/// [`p_value_q_tilde_propagate`].
///
/// # References
///
/// Same method as `p_value_from_q`; see its entry.
pub fn p_value_from_q_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<[Result<Propagated<T, 1>, Unavailable>; 2], UncertainError> {
    p_value_from_q_impl(value, std_dev, correlation, false)
}

fn p_value_q_tilde_impl<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    mask: bool,
) -> Result<[PairOut<T, 2>; 2], UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["q", "mu_over_sigma"], correlation)?;
    let [q, m] = value;
    let [p, z] = p_value_q_tilde(q, m)?;
    let (qf, mf) = (q.to_f64(), m.to_f64());
    let rr = mf * mf;
    // Side A: z = sqrt(q); side B: z = (q + m^2) / (2 m). The join at q = m^2 has no step.
    let za = libm::sqrt(qf);
    let zb = (qf + rr) / (2.0 * mf);
    let da = if qf == 0.0 {
        f64::INFINITY
    } else {
        0.5 / za
    };
    let gza = [da, 0.0];
    let gzb = [0.5 / mf, 0.5 - qf / (2.0 * rr)];
    let gpa = [-phi(za) * gza[0], -phi(za) * gza[1]];
    let gpb = [-phi(zb) * gzb[0], -phi(zb) * gzb[1]];
    let a_own = qf <= rr;
    let sd_seam = uncertain::std_dev_of(&[1.0, -2.0 * mf], &u, r.as_ref());
    let near_seam = sd_seam > 0.0 && (qf - rr).abs() <= 2.0 * sd_seam;
    let (gz, gp) = if near_seam {
        if a_own {
            (
                pick(gza, gzb, &u, r.as_ref()),
                pick(gpa, gpb, &u, r.as_ref()),
            )
        } else {
            (
                pick(gzb, gza, &u, r.as_ref()),
                pick(gpb, gpa, &u, r.as_ref()),
            )
        }
    } else if a_own {
        (gza, gpa)
    } else {
        (gzb, gpb)
    };
    let seam = near_seam.then_some(Warning {
        kind: WarningKind::NearLimit,
        input: "q",
    });
    let warning = seam
        .or_else(|| uncertain::near_limit("q", qf, u[0], 0.0, f64::INFINITY))
        .or_else(|| uncertain::near_limit("mu_over_sigma", mf, u[1], 0.0, f64::INFINITY));
    Ok([
        field(uncertain::finish_masked(
            p,
            gp,
            &u,
            r.as_ref(),
            warning,
            NO_SLOPE,
            mask,
        ))?,
        field(uncertain::finish_masked(
            z,
            gz,
            &u,
            r.as_ref(),
            warning,
            NO_SLOPE,
            mask,
        ))?,
    ])
}

/// The uncertain form of [`p_value_q_tilde`]: the outputs `[p, z]` as [`Field`]s.
///
/// # Usage
///
/// Give `q` and `mu_over_sigma` as [`Measured`]. The formula changes at `q = m^2`
/// (`m = mu_over_sigma`): the value and the slopes of `q` and `m` are equal on both sides
/// (`dz/dq = 1/(2m)` and `dz/dm = 0` there), so the step is 0. Within 2 standard deviations of
/// `q - m^2` the larger `std_dev` of the two sides is given, with the `near_limit` warning
/// (a corner). At `q = 0` the slope of `q` is not finite: see [`p_value_from_q_u`].
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when no
/// output is left.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::{p_value_q_tilde, p_value_q_tilde_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let q = Measured::new(9.0_f64, 0.2).unwrap();
/// let m = Measured::exact(2.0_f64);
/// let [p, _z] = p_value_q_tilde_u(q, m).unwrap();
/// let plain = p_value_q_tilde(9.0_f64, 2.0).unwrap();
/// assert_eq!(p.unwrap().value.to_bits(), plain[0].to_bits());
/// ```
///
/// # How it fits
///
/// The uncertain form of [`p_value_q_tilde`]; [`p_value_q_tilde_propagate`] gives the gradient.
///
/// # See also
///
/// [`p_value_from_q_u`].
///
/// # References
///
/// Same method as `p_value_q_tilde`; see its entry.
pub fn p_value_q_tilde_u<T: Float>(
    q: Measured<T>,
    mu_over_sigma: Measured<T>,
) -> Result<[Field<T>; 2], UncertainError> {
    to_fields(p_value_q_tilde_impl(
        [q.value(), mu_over_sigma.value()],
        [q.std_dev(), mu_over_sigma.std_dev()],
        None,
        true,
    )?)
}

/// The lower-level form of [`p_value_q_tilde_u`]: arrays, optional correlation, gradient.
///
/// # Usage
///
/// The input order is `[q, mu_over_sigma]`; the outputs are `[p, z]`.
///
/// # Errors
///
/// [`UncertainError::Plain`], [`UncertainError::BadStdDev`] and [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::p_value_q_tilde_propagate;
/// let [_, z] = p_value_q_tilde_propagate([9.0_f64, 2.0], [0.0; 2], None).unwrap();
/// assert!((z.unwrap().gradient[0] - 0.25).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`p_value_q_tilde_u`] gives the same through a simpler call.
///
/// # See also
///
/// [`p_value_from_q_propagate`].
///
/// # References
///
/// Same method as `p_value_q_tilde`; see its entry.
pub fn p_value_q_tilde_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<[Result<Propagated<T, 2>, Unavailable>; 2], UncertainError> {
    p_value_q_tilde_impl(value, std_dev, correlation, false)
}

fn cls_from_q_impl<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    mask: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["q", "q_asimov"], correlation)?;
    let [q, qa] = value;
    let c = cls_from_q(q, qa)?;
    let (qf, qaf) = (q.to_f64(), qa.to_f64());
    let (a, b) = (libm::sqrt(qf), libm::sqrt(qaf));
    let (n, d) = (sf64(a), cdf64(b - a));
    let (pa, pd) = (phi(a), phi(b - a));
    let gq = if a == 0.0 {
        f64::INFINITY
    } else {
        (-pa / d + n * pd / (d * d)) / (2.0 * a)
    };
    let gqa = if b == 0.0 {
        f64::NEG_INFINITY
    } else {
        -n * pd / (2.0 * b * d * d)
    };
    let warning = uncertain::near_limit("q", qf, u[0], 0.0, f64::INFINITY)
        .or_else(|| uncertain::near_limit("q_asimov", qaf, u[1], 0.0, f64::INFINITY));
    uncertain::finish_masked(c, [gq, gqa], &u, r.as_ref(), warning, NO_SLOPE, mask)
}

/// The uncertain form of [`cls_from_q`].
///
/// # Usage
///
/// Give `q` and `q_asimov` as [`Measured`]. With `a = sqrt(q)`, `b = sqrt(q_asimov)`,
/// `N = 1 - Phi(a)` and `D = Phi(b - a)` the slopes are
/// `(-phi(a) / D + N phi(b - a) / D^2) / (2a)` for `q` and `-N phi(b - a) / (2 b D^2)` for
/// `q_asimov`. Each square root ends at 0, where the slope is infinite: the result is then
/// unavailable (an error) when that input has `std_dev > 0`. There is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when a
/// used slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::{cls_from_q, cls_from_q_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let q = Measured::new(2.0_f64, 0.1).unwrap();
/// let qa = Measured::new(6.0_f64, 0.1).unwrap();
/// let r = cls_from_q_u(q, qa).unwrap();
/// assert_eq!(r.value.to_bits(), cls_from_q(2.0_f64, 6.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// The uncertain form of [`cls_from_q`]; [`cls_from_q_propagate`] gives the gradient.
///
/// # See also
///
/// [`expected_cls_limit_u`].
///
/// # References
///
/// Same method as `cls_from_q`; see its entry.
pub fn cls_from_q_u<T: Float>(
    q: Measured<T>,
    q_asimov: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    cls_from_q_impl(
        [q.value(), q_asimov.value()],
        [q.std_dev(), q_asimov.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`cls_from_q_u`]: arrays, optional correlation, gradient.
///
/// # Usage
///
/// The order is `[q, q_asimov]`. The gradient is promised, so a slope that is not finite
/// (`q = 0` or `q_asimov = 0`) gives an error also for exact inputs.
///
/// # Errors
///
/// As [`cls_from_q_u`], plus [`UncertainError::BadStdDev`] and [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::cls_from_q_propagate;
/// let p = cls_from_q_propagate([2.0_f64, 6.0], [0.0; 2], None).unwrap();
/// assert!(p.gradient[1] < 0.0);
/// ```
///
/// # How it fits
///
/// [`cls_from_q_u`] gives the same through a simpler call.
///
/// # See also
///
/// [`expected_cls_limit_propagate`].
///
/// # References
///
/// Same method as `cls_from_q`; see its entry.
pub fn cls_from_q_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    cls_from_q_impl(value, std_dev, correlation, false)
}

fn expected_cls_limit_impl<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["sigma", "cl", "n_sigma"], correlation)?;
    let [sigma, cl, n] = value;
    let res = expected_cls_limit(sigma, cl, n)?;
    let (sf_, cf, nf) = (sigma.to_f64(), cl.to_f64(), n.to_f64());
    let p = (1.0 - cf) * cdf64(nf);
    let zp = z_from_p::<f64>(p)?;
    let pz = phi(zp);
    // The slopes of z_from_p hold on both sides of p = 1/2 (the reflection is smooth).
    let g = [
        zp + nf,
        sf_ * cdf64(nf) / pz,
        sf_ * (1.0 - (1.0 - cf) * phi(nf) / pz),
    ];
    let warning = uncertain::near_limit("sigma", sf_, u[0], 0.0, f64::INFINITY)
        .or_else(|| uncertain::near_limit("cl", cf, u[1], 0.0, 1.0));
    uncertain::finish_masked(res, g, &u, r.as_ref(), warning, NO_SLOPE, mask)
}

/// The uncertain form of [`expected_cls_limit`].
///
/// # Usage
///
/// Give `sigma`, `cl` and `n_sigma` as [`Measured`]. With `p = (1 - cl) Phi(n)` and
/// `zp = z_from_p(p)` the slopes are `zp + n`, `sigma Phi(n) / phi(zp)` and
/// `sigma (1 - (1 - cl) phi(n) / phi(zp))`. The inverse is smooth at `p = 1/2` (the
/// reflection of the plain call), so there is no seam. A nominal `sigma` at or below 0 or `cl`
/// outside (0, 1) within 2 standard deviations gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when the
/// `std_dev` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::{expected_cls_limit, expected_cls_limit_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let s = Measured::new(1.0_f64, 0.05).unwrap();
/// let cl = Measured::exact(0.95_f64);
/// let n = Measured::exact(0.0_f64);
/// let r = expected_cls_limit_u(s, cl, n).unwrap();
/// assert_eq!(r.value.to_bits(), expected_cls_limit(1.0_f64, 0.95, 0.0).unwrap().to_bits());
/// ```
///
/// # How it fits
///
/// The uncertain form of [`expected_cls_limit`]; [`expected_cls_limit_propagate`] gives the
/// gradient.
///
/// # See also
///
/// [`cls_from_q_u`].
///
/// # References
///
/// Same method as `expected_cls_limit`; see its entry.
pub fn expected_cls_limit_u<T: Float>(
    sigma: Measured<T>,
    cl: Measured<T>,
    n_sigma: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    expected_cls_limit_impl(
        [sigma.value(), cl.value(), n_sigma.value()],
        [sigma.std_dev(), cl.std_dev(), n_sigma.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`expected_cls_limit_u`]: arrays, optional correlation, gradient.
///
/// # Usage
///
/// The order is `[sigma, cl, n_sigma]`.
///
/// # Errors
///
/// As [`expected_cls_limit_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asymptotic::expected_cls_limit_propagate;
/// let p = expected_cls_limit_propagate([1.0_f64, 0.95, 0.0], [0.0; 3], None).unwrap();
/// assert!((p.gradient[0] - p.output.value).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`expected_cls_limit_u`] gives the same through a simpler call.
///
/// # See also
///
/// [`cls_from_q_propagate`].
///
/// # References
///
/// Same method as `expected_cls_limit`; see its entry.
pub fn expected_cls_limit_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    expected_cls_limit_impl(value, std_dev, correlation, false)
}
