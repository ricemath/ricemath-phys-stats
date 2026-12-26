// The uncertain forms (`_u` and `_propagate`) of the functions of `asimov.rs`. This file is
// included into `asimov.rs`, so it shares the private items `g` and `h` of that module.

use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError, Unavailable};

/// A value with its partial derivatives for `(s, b, sigma_b)`, in `f64`. Private helper for the
/// exact derivative of [`asimov_discovery_z_unc`]; the branch of the plain call is kept.
#[derive(Clone, Copy)]
struct Dual {
    v: f64,
    d: [f64; 3],
}

impl Dual {
    fn var(v: f64, i: usize) -> Self {
        let mut d = [0.0; 3];
        if let Some(x) = d.get_mut(i) {
            *x = 1.0;
        }
        Self { v, d }
    }
    fn scaled(self, k: f64) -> [f64; 3] {
        let mut d = [0.0; 3];
        for (o, x) in d.iter_mut().zip(self.d) {
            *o = k * x;
        }
        d
    }
    fn add(self, o: Self) -> Self {
        let mut d = [0.0; 3];
        for ((r, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *r = a + b;
        }
        Self { v: self.v + o.v, d }
    }
    fn sub(self, o: Self) -> Self {
        let mut d = [0.0; 3];
        for ((r, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *r = a - b;
        }
        Self { v: self.v - o.v, d }
    }
    fn mul(self, o: Self) -> Self {
        let mut d = [0.0; 3];
        for ((r, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *r = a * o.v + self.v * b;
        }
        Self { v: self.v * o.v, d }
    }
    fn div(self, o: Self) -> Self {
        let mut d = [0.0; 3];
        for ((r, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *r = (a * o.v - self.v * b) / (o.v * o.v);
        }
        Self { v: self.v / o.v, d }
    }
    /// `g(x) = ln(1 + x) - x` with `g'(x) = -x / (1 + x)`.
    fn g(self) -> Self {
        Self {
            v: g::<f64>(self.v),
            d: self.scaled(-self.v / (1.0 + self.v)),
        }
    }
    fn ln_1p(self) -> Self {
        Self {
            v: libm::log1p(self.v),
            d: self.scaled(1.0 / (1.0 + self.v)),
        }
    }
}

const NO_SLOPE: &str = "the slope is not finite";

fn z_u_pair<T: Float>(
    f: fn(T, T) -> Result<T, Error>,
    slopes: fn(f64, f64, f64) -> [f64; 2],
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["s", "b"], correlation)?;
    let [s, b] = value;
    let z = f(s, b)?;
    let (sf, bf) = (s.to_f64(), b.to_f64());
    let warning = uncertain::near_limit("s", sf, u[0], 0.0, f64::INFINITY)
        .or_else(|| uncertain::near_limit("b", bf, u[1], 0.0, f64::INFINITY));
    let g = slopes(sf, bf, z.to_f64());
    uncertain::finish(z, g, &u, r.as_ref(), warning, NO_SLOPE)
}

fn discovery_slopes(s: f64, b: f64, z: f64) -> [f64; 2] {
    if s == 0.0 || z == 0.0 {
        return [1.0 / libm::sqrt(b), 0.0];
    }
    let x = s / b;
    [libm::log1p(x) / z, g::<f64>(x) / z]
}

fn exclusion_slopes(s: f64, b: f64, z: f64) -> [f64; 2] {
    if s == 0.0 || z == 0.0 {
        return [1.0 / libm::sqrt(b), 0.0];
    }
    let x = s / b;
    [x / (1.0 + x) / z, (-g::<f64>(x) - x * x / (1.0 + x)) / z]
}

/// The uncertain form of [`asimov_discovery_z`].
///
/// # Usage
///
/// Give `s` and `b` as [`Measured`] (event counts). The value has the bits of the plain result.
/// The slopes are `ln(1 + s/b) / Z` and `g(s/b) / Z`. A nominal value within 2 standard
/// deviations of the edge of its range (`s` below 0, `b` at or below 0) gives the `near_limit`
/// warning for that input. There is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when the
/// standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asimov::{asimov_discovery_z, asimov_discovery_z_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let s = Measured::new(10.0_f64, 1.0).unwrap();
/// let b = Measured::new(100.0_f64, 0.0).unwrap();
/// let r = asimov_discovery_z_u(s, b).unwrap();
/// assert_eq!(r.value.to_bits(), asimov_discovery_z(10.0_f64, 100.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// The uncertain form of [`asimov_discovery_z`]; [`asimov_discovery_z_propagate`] gives the
/// gradient.
///
/// # See also
///
/// [`asimov_exclusion_z_u`], [`asimov_discovery_z_unc_u`].
///
/// # References
///
/// Same method as `asimov_discovery_z`; see its entry.
pub fn asimov_discovery_z_u<T: Float>(
    s: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    asimov_discovery_z_propagate([s.value(), b.value()], [s.std_dev(), b.std_dev()], None)
        .map(|p| p.output)
}

/// The lower-level form of [`asimov_discovery_z_u`]: arrays, optional correlation, full gradient.
///
/// # Usage
///
/// The order is `[s, b]`. The gradient is also given for exact inputs.
///
/// # Errors
///
/// As [`asimov_discovery_z_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asimov::asimov_discovery_z_propagate;
/// let p = asimov_discovery_z_propagate([0.0_f64, 4.0], [0.0, 0.0], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!((p.gradient[0] - 0.5).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`asimov_discovery_z_u`] calls this function.
///
/// # See also
///
/// [`asimov_exclusion_z_propagate`].
///
/// # References
///
/// Same method as `asimov_discovery_z`; see its entry.
pub fn asimov_discovery_z_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    z_u_pair(
        asimov_discovery_z::<T>,
        discovery_slopes,
        value,
        std_dev,
        correlation,
    )
}

/// The uncertain form of [`asimov_exclusion_z`].
///
/// # Usage
///
/// Give `s` and `b` as [`Measured`]. Slopes: `x / ((1 + x) Z)` for `s` and
/// `(-g(x) - x^2 / (1 + x)) / Z` for `b`, with `x = s/b`. Warnings as for
/// [`asimov_discovery_z_u`]. There is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when the
/// standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asimov::{asimov_exclusion_z, asimov_exclusion_z_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let s = Measured::new(5.0_f64, 0.5).unwrap();
/// let b = Measured::exact(50.0_f64);
/// let r = asimov_exclusion_z_u(s, b).unwrap();
/// assert_eq!(r.value.to_bits(), asimov_exclusion_z(5.0_f64, 50.0).unwrap().to_bits());
/// ```
///
/// # How it fits
///
/// The uncertain form of [`asimov_exclusion_z`]; [`asimov_exclusion_z_propagate`] gives the
/// gradient.
///
/// # See also
///
/// [`asimov_discovery_z_u`].
///
/// # References
///
/// Same method as `asimov_exclusion_z`; see its entry.
pub fn asimov_exclusion_z_u<T: Float>(
    s: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    asimov_exclusion_z_propagate([s.value(), b.value()], [s.std_dev(), b.std_dev()], None)
        .map(|p| p.output)
}

/// The lower-level form of [`asimov_exclusion_z_u`]: arrays, optional correlation, full gradient.
///
/// # Usage
///
/// The order is `[s, b]`.
///
/// # Errors
///
/// As [`asimov_exclusion_z_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asimov::asimov_exclusion_z_propagate;
/// let p = asimov_exclusion_z_propagate([0.0_f64, 4.0], [0.0, 0.0], None).unwrap();
/// assert!((p.gradient[0] - 0.5).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`asimov_exclusion_z_u`] calls this function.
///
/// # See also
///
/// [`asimov_discovery_z_propagate`].
///
/// # References
///
/// Same method as `asimov_exclusion_z`; see its entry.
pub fn asimov_exclusion_z_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    z_u_pair(
        asimov_exclusion_z::<T>,
        exclusion_slopes,
        value,
        std_dev,
        correlation,
    )
}

/// The uncertain form of [`asimov_discovery_z_unc`], with `sigma_b` as a third measured input.
///
/// # Usage
///
/// Give `s`, `b` and `sigma_b` as [`Measured`]. The derivatives come from the same formula and
/// branch as the plain call (a private value-with-derivatives type). At `s = 0` the slope of `s`
/// is `1 / sqrt(b + sigma_b^2)` and the others are 0. Warnings: `s` below 0, `b` at or below 0,
/// `sigma_b` below 0 within 2 standard deviations. The two branches meet at `s = b / 2` with the
/// same value and slope, so there is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when the
/// standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asimov::{asimov_discovery_z_unc, asimov_discovery_z_unc_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v| Measured::new(v, 0.1_f64).unwrap();
/// let r = asimov_discovery_z_unc_u(m(10.0), m(100.0), m(5.0)).unwrap();
/// let plain = asimov_discovery_z_unc(10.0_f64, 100.0, 5.0).unwrap();
/// assert_eq!(r.value.to_bits(), plain.to_bits());
/// ```
///
/// # How it fits
///
/// The uncertain form of [`asimov_discovery_z_unc`]; [`asimov_discovery_z_unc_propagate`] gives
/// the gradient.
///
/// # See also
///
/// [`asimov_discovery_z_u`].
///
/// # References
///
/// Same method as `asimov_discovery_z_unc`; see its entry.
pub fn asimov_discovery_z_unc_u<T: Float>(
    s: Measured<T>,
    b: Measured<T>,
    sigma_b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    asimov_discovery_z_unc_propagate(
        [s.value(), b.value(), sigma_b.value()],
        [s.std_dev(), b.std_dev(), sigma_b.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`asimov_discovery_z_unc_u`]: arrays, optional correlation, gradient.
///
/// # Usage
///
/// The order is `[s, b, sigma_b]`.
///
/// # Errors
///
/// As [`asimov_discovery_z_unc_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::asimov::asimov_discovery_z_unc_propagate;
/// let p = asimov_discovery_z_unc_propagate([0.0_f64, 4.0, 1.0], [0.0; 3], None).unwrap();
/// assert!((p.gradient[0] - 1.0 / 5.0_f64.sqrt()).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`asimov_discovery_z_unc_u`] calls this function.
///
/// # See also
///
/// [`asimov_discovery_z_propagate`].
///
/// # References
///
/// Same method as `asimov_discovery_z_unc`; see its entry.
pub fn asimov_discovery_z_unc_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["s", "b", "sigma_b"], correlation)?;
    let [s, b, sg] = value;
    let z = asimov_discovery_z_unc(s, b, sg)?;
    let (sf, bf, gf) = (s.to_f64(), b.to_f64(), sg.to_f64());
    let warning = uncertain::near_limit("s", sf, u[0], 0.0, f64::INFINITY)
        .or_else(|| uncertain::near_limit("b", bf, u[1], 0.0, f64::INFINITY))
        .or_else(|| uncertain::near_limit("sigma_b", gf, u[2], 0.0, f64::INFINITY));
    let s2f = gf * gf;
    let grad = if s2f <= 0.0 {
        let [a, c] = discovery_slopes(sf, bf, asimov_discovery_z::<f64>(sf, bf)?);
        [a, c, 0.0]
    } else if sf == 0.0 || z.to_f64() == 0.0 {
        [1.0 / libm::sqrt(bf + s2f), 0.0, 0.0]
    } else {
        let (ds, db, dg) = (Dual::var(sf, 0), Dual::var(bf, 1), Dual::var(gf, 2));
        let s2 = dg.mul(dg);
        let sb = ds.add(db);
        let d = db.mul(db).add(sb.mul(s2));
        let a = ds.mul(db).div(d);
        let c = db.add(s2);
        let bb = s2.mul(ds).div(db.mul(c));
        let cc = db.mul(db).div(s2);
        let q2 = if sf <= 0.5 * bf {
            let hh = ds.mul(db);
            let lead = hh.mul(hh).div(d.mul(c));
            lead.add(sb.mul(a.g())).sub(cc.mul(bb.g()))
        } else {
            sb.mul(a.ln_1p()).sub(cc.mul(bb.ln_1p()))
        };
        if q2.v <= 0.0 {
            return Err(UncertainError::Unavailable(Unavailable { reason: NO_SLOPE }));
        }
        let zf = libm::sqrt(2.0 * q2.v);
        [q2.d[0] / zf, q2.d[1] / zf, q2.d[2] / zf]
    };
    uncertain::finish(z, grad, &u, r.as_ref(), warning, NO_SLOPE)
}
