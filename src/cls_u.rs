// The uncertain forms (`_u` and `_propagate`) of `cls_values`, `cls_upper_limit` and
// `cls_expected_limits`. This file is included into `cls.rs`.

use crate::error::MAX_MEAN;
use crate::poisson::pmf;
use crate::uncertain::{
    self, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    WarningKind,
};

const TOP: f64 = MAX_MEAN as f64;

/// The uncertain form of [`cls_values`]: `[CLs+b, CLb, CLs]`, each a [`Field`]. `n` is exact.
///
/// # Usage
///
/// Give `s` and `b` as [`Measured`] (each in `[0, 10^7]`). The slopes use `d CDF(n; m) / dm =
/// -P(n; m)`: `CLs+b` gives `-P(n; s + b)` for both inputs, `CLb` gives `-P(n; b)` for `b` and 0
/// for `s`, and `CLs` follows by the quotient rule. A nominal input within 2 standard deviations
/// of 0 or of `10^7` gives `near_limit`. There is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when no
/// output has a finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cls::{cls_values, cls_values_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let (s, b) = (Measured::new(3.0_f64, 0.3).unwrap(), Measured::new(4.0_f64, 0.4).unwrap());
/// let r = cls_values_u(5, s, b).unwrap();
/// assert_eq!(r[2].unwrap().value.to_bits(), cls_values(5, 3.0_f64, 4.0).unwrap()[2].to_bits());
/// ```
///
/// # How it fits
///
/// [`cls_values_propagate`] gives the gradients.
///
/// # See also
///
/// [`cls_upper_limit_u`].
///
/// # References
///
/// Same method as `cls_values`; see its entry.
pub fn cls_values_u<T: Float>(
    n: u32,
    s: Measured<T>,
    b: Measured<T>,
) -> Result<[Field<T>; 3], UncertainError> {
    let p = cls_values_propagate(
        n,
        [s.value(), b.value()],
        [s.std_dev(), b.std_dev()],
        None,
    )?;
    uncertain::fields(p)
}

/// The lower-level form of [`cls_values_u`]: arrays `[s, b]`, optional correlation, gradients.
///
/// # Usage
///
/// Each gradient is `[d/ds, d/db]`, also when an input is exact.
///
/// # Errors
///
/// As [`cls_values_u`], plus [`UncertainError::BadStdDev`] and [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cls::cls_values_propagate;
/// let p = cls_values_propagate(5, [3.0_f64, 4.0], [0.0, 0.0], None).unwrap();
/// assert!(p[0].unwrap().gradient[0] < 0.0);
/// ```
///
/// # How it fits
///
/// [`cls_values_u`] calls this function.
///
/// # See also
///
/// [`cls_upper_limit_propagate`].
///
/// # References
///
/// Same method as `cls_values`; see its entry.
pub fn cls_values_propagate<T: Float>(
    n: u32,
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<[Result<Propagated<T, 2>, Unavailable>; 3], UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["s", "b"], correlation)?;
    let [s, b] = value;
    let v = cls_values(n, s, b)?;
    let (sf, bf) = (s.to_f64(), b.to_f64());
    let p1 = pmf(n, sf + bf);
    let p0 = pmf(n, bf);
    let cb = cdf(n, bf);
    let csb = cdf(n, sf + bf);
    let w = uncertain::near_limit("s", sf, u[0], 0.0, TOP)
        .or_else(|| uncertain::near_limit("b", bf, u[1], 0.0, TOP));
    let why = "the slope is not finite";
    let ru = r.as_ref();
    Ok([
        uncertain::out(v[0], [-p1, -p1], &u, ru, w, why),
        uncertain::out(v[1], [0.0, -p0], &u, ru, w, why),
        uncertain::out(
            v[2],
            [-p1 / cb, -p1 / cb + csb * p0 / (cb * cb)],
            &u,
            ru,
            w,
            why,
        ),
    ])
}

/// The slope `[d/db, d/dcl]` of the upper limit `s` of `count` events, by the implicit derivative
/// of `CDF(n; s + b) - (1 - cl) CDF(n; b) = 0`.
fn upper_slopes(count: u32, bf: f64, cl: f64, s: f64) -> [f64; 2] {
    let p1 = pmf(count, s + bf);
    let p0 = pmf(count, bf);
    [-1.0 + (1.0 - cl) * p0 / p1, cdf(count, bf) / p1]
}

/// The uncertain form of [`cls_upper_limit`]. `n` is exact; `b` and `cl` are measured.
///
/// # Usage
///
/// Give `b` (in `[0, 10^7]`) and `cl` (in `(0, 1)`) as [`Measured`]. The limit `s` solves
/// `CDF(n; s + b) = (1 - cl) CDF(n; b)`, so the slopes are the implicit ones: `ds/dcl = CDF(n; b)
/// / P(n; s + b)` and `ds/db = -1 + (1 - cl) P(n; b) / P(n; s + b)`; never a derivative of the
/// root loop. A nominal input within 2 standard deviations of its range edge gives `near_limit`.
/// There is no seam.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when the
/// slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cls::{cls_upper_limit, cls_upper_limit_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let (b, cl) = (Measured::new(2.0_f64, 0.2).unwrap(), Measured::new(0.95_f64, 0.01).unwrap());
/// let r = cls_upper_limit_u(3, b, cl).unwrap();
/// assert_eq!(r.value.to_bits(), cls_upper_limit(3, 2.0_f64, 0.95).unwrap().to_bits());
/// ```
///
/// # How it fits
///
/// [`cls_upper_limit_propagate`] gives the gradient.
///
/// # See also
///
/// [`cls_expected_limits_u`].
///
/// # References
///
/// Same method as `cls_upper_limit`; see its entry.
pub fn cls_upper_limit_u<T: Float>(
    n: u32,
    b: Measured<T>,
    cl: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    cls_upper_limit_propagate(
        n,
        [b.value(), cl.value()],
        [b.std_dev(), cl.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`cls_upper_limit_u`]: arrays `[b, cl]`, optional correlation, gradient.
///
/// # Usage
///
/// The gradient is `[ds/db, ds/dcl]`, also when an input is exact.
///
/// # Errors
///
/// As [`cls_upper_limit_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cls::cls_upper_limit_propagate;
/// let p = cls_upper_limit_propagate(3, [2.0_f64, 0.95], [0.0, 0.0], None).unwrap();
/// assert!(p.gradient[1] > 0.0);
/// ```
///
/// # How it fits
///
/// [`cls_upper_limit_u`] calls this function.
///
/// # See also
///
/// [`cls_values_propagate`].
///
/// # References
///
/// Same method as `cls_upper_limit`; see its entry.
pub fn cls_upper_limit_propagate<T: Float>(
    n: u32,
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["b", "cl"], correlation)?;
    let [b, cl] = value;
    let v = cls_upper_limit(n, b, cl)?;
    let (bf, cf) = (b.to_f64(), cl.to_f64());
    let g = upper_slopes(n, bf, cf, v.to_f64());
    let w = uncertain::near_limit("b", bf, u[0], 0.0, TOP)
        .or_else(|| uncertain::near_limit("cl", cf, u[1], 0.0, 1.0));
    uncertain::finish(v, g, &u, r.as_ref(), w, "the slope is not finite")
}

/// The background quantile count: the smallest `n` with `CDF(n; b) >= q`.
fn quantile_count(b: f64, q: f64) -> Option<u32> {
    let mut n = 0;
    while cdf(n, b) < q {
        if n >= MAX_COUNT {
            return None;
        }
        n += 1;
    }
    Some(n)
}

/// The count of the side of a quantile seam at `b` that differs from `k0` within `lo..=hi`.
/// Bisection finds the seam in `b`; the result is the largest `b` that still has count `k0`.
fn seam_at(k0: u32, q: f64, b0: f64, other: f64) -> f64 {
    let (mut near, mut far) = (b0, other);
    for _ in 0..50 {
        let mid = f64::midpoint(near, far);
        if quantile_count(mid, q) == Some(k0) {
            near = mid;
        } else {
            far = mid;
        }
    }
    near
}

/// The uncertain form of [`cls_expected_limits`]: five [`Field`]s. `b` and `cl` are measured.
///
/// # Usage
///
/// Give `b` (in `(0, 10^7]`) and `cl` (in `(0, 1)`) as [`Measured`]. Each limit is
/// [`cls_upper_limit`] at the background quantile count `k` of its band, so the slopes are those
/// of [`cls_upper_limit_u`] at that `k`. SEAM: `k` is a step function of `b`. When `b` +/- 2
/// standard deviations changes `k`, the step `s` of the limit across the seam and the standard
/// deviation of each side are calculated at run time; `u` is the largest. When `s <= 0.01 u` the
/// result is a corner: `near_limit` for `b`, the gradient of the side that gives `u` scaled by
/// `(u + s) / u`. When `s` is larger the band is unavailable (a jump) and the other bands are
/// normal.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when no
/// band is available.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cls::{cls_expected_limits, cls_expected_limits_u};
/// use ricemath_phys_stats::uncertain::Measured;
/// let (b, cl) = (Measured::new(5.0_f64, 0.0).unwrap(), Measured::new(0.95_f64, 0.01).unwrap());
/// let r = cls_expected_limits_u(b, cl).unwrap();
/// let plain = cls_expected_limits(5.0_f64, 0.95).unwrap();
/// assert_eq!(r[2].unwrap().value.to_bits(), plain[2].to_bits());
/// ```
///
/// # How it fits
///
/// [`cls_expected_limits_propagate`] gives the gradients.
///
/// # See also
///
/// [`cls_upper_limit_u`].
///
/// # References
///
/// Same method as `cls_expected_limits`; see its entry.
pub fn cls_expected_limits_u<T: Float>(
    b: Measured<T>,
    cl: Measured<T>,
) -> Result<[Field<T>; 5], UncertainError> {
    let p = cls_expected_limits_propagate(
        [b.value(), cl.value()],
        [b.std_dev(), cl.std_dev()],
        None,
    )?;
    uncertain::fields(p)
}

/// The lower-level form of [`cls_expected_limits_u`]: arrays `[b, cl]`, optional correlation,
/// gradients.
///
/// # Usage
///
/// Each gradient is `[ds/db, ds/dcl]` at the quantile count of the nominal `b`, also when an
/// input is exact. A band at a jump is `Err(Unavailable)` in the array.
///
/// # Errors
///
/// As [`cls_expected_limits_u`], plus [`UncertainError::BadStdDev`] and
/// [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::cls::cls_expected_limits_propagate;
/// let p = cls_expected_limits_propagate([5.0_f64, 0.95], [0.0, 0.0], None).unwrap();
/// assert!(p[2].unwrap().gradient[1] > 0.0);
/// ```
///
/// # How it fits
///
/// [`cls_expected_limits_u`] calls this function.
///
/// # See also
///
/// [`cls_upper_limit_propagate`].
///
/// # References
///
/// Same method as `cls_expected_limits`; see its entry.
pub fn cls_expected_limits_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<[Result<Propagated<T, 2>, Unavailable>; 5], UncertainError> {
    let (u, r) = uncertain::inputs(&std_dev, &["b", "cl"], correlation)?;
    let [b, cl] = value;
    let v = cls_expected_limits(b, cl)?;
    let (bf, cf) = (b.to_f64(), cl.to_f64());
    let alpha = 1.0 - cf;
    let qs = [
        normal_cdf(-2.0_f64)?,
        normal_cdf(-1.0_f64)?,
        0.5,
        normal_cdf(1.0_f64)?,
        normal_cdf(2.0_f64)?,
    ];
    let range = uncertain::near_limit("b", bf, u[0], 0.0, TOP)
        .or_else(|| uncertain::near_limit("cl", cf, u[1], 0.0, 1.0));
    let probes = [bf - 2.0 * u[0], bf + 2.0 * u[0]];
    let mut out = [Err(Unavailable { reason: "" }); 5];
    for ((slot, q), val) in out.iter_mut().zip(qs).zip(v) {
        let k0 = quantile_count(bf, q).unwrap_or(0);
        let s0 = upper_at(k0, bf, alpha)?.to_f64();
        let g0 = upper_slopes(k0, bf, cf, s0);
        let mut best = (uncertain::std_dev_of(&g0, &u, r.as_ref()), g0);
        let mut step = 0.0_f64;
        let mut seam = false;
        if u[0] > 0.0 {
            for pb in probes {
                if !(pb > 0.0 && pb <= TOP) {
                    continue;
                }
                let Some(k1) = quantile_count(pb, q) else {
                    continue;
                };
                if k1 == k0 {
                    continue;
                }
                seam = true;
                let s1 = upper_at(k1, bf, alpha)?.to_f64();
                let g1 = upper_slopes(k1, bf, cf, s1);
                let sd1 = uncertain::std_dev_of(&g1, &u, r.as_ref());
                if sd1 > best.0 {
                    best = (sd1, g1);
                }
                let edge = seam_at(k0, q, bf, pb);
                let a: f64 = upper_at(k0, edge, alpha)?;
                let c: f64 = upper_at(k1, edge, alpha)?;
                step = step.max((a - c).abs());
            }
        }
        *slot = if seam && step > 0.01 * best.0 {
            Err(Unavailable {
                reason: "the quantile count changes within 2 std_dev of b and the limit jumps",
            })
        } else if seam {
            let scale = if best.0 > 0.0 { (best.0 + step) / best.0 } else { 1.0 };
            let g = [best.1[0] * scale, best.1[1] * scale];
            let w = Some(Warning {
                kind: WarningKind::NearLimit,
                input: "b",
            });
            uncertain::out(val, g, &u, r.as_ref(), w, "the slope is not finite")
        } else {
            uncertain::out(val, g0, &u, r.as_ref(), range, "the slope is not finite")
        };
    }
    Ok(out)
}
