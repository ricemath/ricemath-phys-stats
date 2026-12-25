//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! A [`Measured`] is a value with a standard deviation. A `_u` function takes one `Measured` for
//! each real input and gives an [`Uncertain`] result. The value of the result has the bits of the
//! plain call. The standard deviation comes from the exact partial derivatives of the function
//! (calculated in `f64`) and the optional correlation matrix of the inputs.

use crate::{Error, Float};
use core::fmt;

/// A value with a standard deviation (same unit as the value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number.
    ///
    /// # Usage
    ///
    /// Give the value and its standard deviation (same unit as the value).
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or `NaN`. The value is
    /// not checked here: the function that receives it checks its range.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_phys_stats::uncertain::Measured;
    /// let m = Measured::new(2.0_f64, 0.1).unwrap();
    /// assert_eq!(m.value(), 2.0);
    /// assert!(Measured::new(2.0_f64, -1.0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`] for a number without uncertainty.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measurednew`.
    /// The definition or the derivation is in the method section.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number (`std_dev` 0).
    ///
    /// # Usage
    ///
    /// Use for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_phys_stats::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.5_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredexact`.
    /// The definition or the derivation is in the method section.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Reads the value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_phys_stats::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.5_f64).value(), 1.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measured-accessors`.
    /// The definition or the derivation is in the method section.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Reads the standard deviation.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_phys_stats::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.5_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measured-accessors`.
    /// The definition or the derivation is in the method section.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The value plus or minus 2 standard deviations of an input leaves its range, or is near a
    /// corner of the function.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with an uncertainty.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value (the bits of the plain result).
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no valid uncertainty, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or `NaN`.
    BadStdDev {
        /// The input (empty when not known).
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output has no valid uncertainty.
    Unavailable(Unavailable),
    /// The plain call gives this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the result and the full gradient (the
/// partial derivative of every input, also of an exact input).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivatives, in the order of the inputs.
    pub gradient: [T; N],
}

fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).and_then(|r| r.get(j)).copied().unwrap_or(0.0)
}

fn put<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(c) = m.get_mut(i).and_then(|r| r.get_mut(j)) {
        *c = v;
    }
}

const TOL: f64 = 1e-9;

/// Checks a correlation matrix: symmetric, diagonal 1, positive semidefinite.
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        let d = at(r, i, i);
        if !(d.is_finite() && (d - 1.0).abs() <= TOL) {
            return bad("must have 1 on the diagonal");
        }
        for j in 0..i {
            let (a, b) = (at(r, i, j), at(r, j, i));
            if !(a.is_finite() && b.is_finite() && (a - b).abs() <= TOL) {
                return bad("must be symmetric");
            }
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = at(r, j, j);
        for k in 0..j {
            d -= at(&l, j, k) * at(&l, j, k);
        }
        if d < -TOL {
            return bad("must be positive semidefinite");
        }
        let root = if d <= TOL { 0.0 } else { libm::sqrt(d) };
        put(&mut l, j, j, root);
        for i in (j + 1)..N {
            let mut s = at(r, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            if root > 0.0 {
                put(&mut l, i, j, s / root);
            } else if s.abs() > TOL {
                return bad("must be positive semidefinite");
            }
        }
    }
    Ok(())
}

/// The standard deviation of a linear combination: sqrt of the sum over i and j of
/// `g[i] g[j] u[i] u[j] r[i][j]`. `r` is the identity when `None`.
pub(crate) fn std_dev_of<const N: usize>(
    g: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut var = 0.0_f64;
    for i in 0..N {
        let a = g.get(i).copied().unwrap_or(0.0) * u.get(i).copied().unwrap_or(0.0);
        for j in 0..N {
            let b = g.get(j).copied().unwrap_or(0.0) * u.get(j).copied().unwrap_or(0.0);
            let c = match r {
                Some(m) => at(m, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            var += a * b * c;
        }
    }
    if var > 0.0 { libm::sqrt(var) } else { 0.0 }
}

/// The checked standard deviations and correlation matrix of a `_propagate` call, in `f64`.
pub(crate) type Checked<const N: usize> = ([f64; N], Option<[[f64; N]; N]>);

/// The inputs of a `_propagate` call as `f64`, checked.
pub(crate) fn inputs<T: Float, const N: usize>(
    std_dev: &[T; N],
    names: &[&'static str; N],
    correlation: Option<&[[T; N]; N]>,
) -> Result<Checked<N>, UncertainError> {
    let mut u = [0.0_f64; N];
    for ((slot, s), name) in u.iter_mut().zip(std_dev).zip(names) {
        if !(s.is_finite() && *s >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: name });
        }
        *slot = s.to_f64();
    }
    let r = match correlation {
        Some(m) => {
            let mut out = [[0.0_f64; N]; N];
            for (orow, row) in out.iter_mut().zip(m) {
                for (o, v) in orow.iter_mut().zip(row) {
                    *o = v.to_f64();
                }
            }
            check_correlation(&out)?;
            Some(out)
        }
        None => None,
    };
    Ok((u, r))
}

/// Builds the result from the value, the exact gradient (in `f64`) and the checked inputs.
/// An infinite or `NaN` gradient or standard deviation gives an error, never a wrong number.
pub(crate) fn finish<T: Float, const N: usize>(
    value: T,
    g: [f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
    reason: &'static str,
) -> Result<Propagated<T, N>, UncertainError> {
    let s = std_dev_of(&g, u, r);
    let std_dev = T::from_f64(s);
    let mut gradient = [T::ZERO; N];
    let mut ok = std_dev.is_finite();
    for (o, v) in gradient.iter_mut().zip(&g) {
        *o = T::from_f64(*v);
        ok &= o.is_finite();
    }
    if !ok {
        return Err(UncertainError::Unavailable(Unavailable { reason }));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev,
            warning,
        },
        gradient,
    })
}

/// The `near_limit` warning for `input` when `value` +/- 2 `std_dev` leaves `[lo, hi)`.
pub(crate) fn near_limit(
    input: &'static str,
    value: f64,
    std_dev: f64,
    lo: f64,
    hi: f64,
) -> Option<Warning> {
    if value - 2.0 * std_dev < lo || value + 2.0 * std_dev >= hi {
        Some(Warning {
            kind: WarningKind::NearLimit,
            input,
        })
    } else {
        None
    }
}

/// Like [`finish`], with the rule for exact inputs: when `mask` is true (a `_u` call) the slope
/// of an input with standard deviation 0 is not used, so an infinite slope of an exact input
/// does not matter. A slope that is not finite for an input that is used gives
/// [`UncertainError::Unavailable`] with `reason`. When `mask` is false (a `_propagate` call)
/// every slope must be finite.
pub(crate) fn finish_masked<T: Float, const N: usize>(
    value: T,
    g: [f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
    reason: &'static str,
    mask: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let mut used = g;
    for (slot, s) in used.iter_mut().zip(u) {
        if (mask && *s == 0.0) || (*slot).is_finite() {
            if mask && *s == 0.0 {
                *slot = 0.0;
            }
        } else {
            return Err(UncertainError::Unavailable(Unavailable { reason }));
        }
    }
    let std_dev = T::from_f64(std_dev_of(&used, u, r));
    let mut gradient = [T::ZERO; N];
    let mut ok = std_dev.is_finite();
    for (o, v) in gradient.iter_mut().zip(&g) {
        *o = T::from_f64(*v);
        ok &= mask || o.is_finite();
    }
    if !ok {
        return Err(UncertainError::Unavailable(Unavailable { reason }));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev,
            warning,
        },
        gradient,
    })
}

/// One output of a multi-output `_propagate` call: the [`Unavailable`] reason replaces an error
/// that says only that this output has no finite slope.
pub(crate) fn out<T: Float, const N: usize>(
    value: T,
    g: [f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
    reason: &'static str,
) -> Result<Propagated<T, N>, Unavailable> {
    finish(value, g, u, r, warning, reason).map_err(|e| match e {
        UncertainError::Unavailable(x) => x,
        _ => Unavailable { reason },
    })
}

/// The `_u` outputs of a multi-output call; when every output is unavailable, the first reason
/// is the error.
pub(crate) fn fields<T: Float, const N: usize, const M: usize>(
    a: [Result<Propagated<T, N>, Unavailable>; M],
) -> Result<[Field<T>; M], UncertainError> {
    if let Some(Err(first)) = a.first() {
        if a.iter().all(Result::is_err) {
            return Err(UncertainError::Unavailable(*first));
        }
    }
    Ok(a.map(|r| r.map(|p| p.output)))
}
