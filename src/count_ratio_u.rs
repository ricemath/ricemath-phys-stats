// Independent exposure uncertainties; confidence level and prior remain fixed settings.
use crate::uncertain::{self, Measured, Uncertain, UncertainError};

/// Rate-ratio interval with independent measured exposures and exact counts/settings.
///
/// Precision: analytic first-order slopes in f64; nominal values retain the plain bits.
/// Each finite limit has relative deviation `hypot(u_a / e_a, u_b / e_b)`.
/// An absent upper limit stays absent.
///
/// # Errors
/// Plain errors or a deviation outside the output type's finite range.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::{count_ratio::count_ratio_interval_u, RatioMethod, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, 0.01).unwrap();
/// let (lo, hi) = count_ratio_interval_u(5, 12, m(2.0), m(3.0), 0.9, RatioMethod::Exact).unwrap();
/// assert!(lo.std_dev > 0.0 && hi.is_some());
/// ```
///
/// # References
///
/// Same method as `count_ratio_interval`; see its entry.
pub fn count_ratio_interval_u<T: Float>(
    a: u32, b: u32, exposure_a: Measured<T>, exposure_b: Measured<T>,
    cl: T, method: RatioMethod<T>,
) -> Result<(Uncertain<T>, Option<Uncertain<T>>), UncertainError> {
    let (low, high) = count_ratio_interval(a, b, exposure_a.value(), exposure_b.value(), cl, method)?;
    let ea = exposure_a.value().to_f64();
    let eb = exposure_b.value().to_f64();
    let u = [exposure_a.std_dev().to_f64(), exposure_b.std_dev().to_f64()];
    let warning = uncertain::near_limit("exposure_a", ea, u[0], 0.0, f64::INFINITY)
        .or_else(|| uncertain::near_limit("exposure_b", eb, u[1], 0.0, f64::INFINITY));
    let make = |v: T| {
        uncertain::finish_masked(v, [-v.to_f64() / ea, v.to_f64() / eb], &u, None,
            warning, "rate-ratio deviation out of range", true).map(|r| r.output)
    };
    Ok((make(low)?, high.map(make).transpose()?))
}

/// Hardness interval with independent measured exposures; other inputs are exact settings.
///
/// Precision: analytic first-order slopes in f64, rounded to T. The slope with respect to
/// log exposure is `2 r / (1 + r)^2`, or `(1 - h^2) / 2` for hardness `h`.
/// The mapped absent upper ratio limit is the exact hardness endpoint 1.
///
/// # Errors
/// Plain errors or a deviation outside the output type's finite range.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::{count_ratio::hardness_ratio_interval_u, RatioMethod, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, 0.01).unwrap();
/// let r = hardness_ratio_interval_u(5, 12, m(2.0), m(3.0), 0.9, RatioMethod::Exact).unwrap();
/// assert!(r[0].std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method as `hardness_ratio_interval`; see its entry.
pub fn hardness_ratio_interval_u<T: Float>(
    hard: u32, soft: u32, exposure_hard: Measured<T>, exposure_soft: Measured<T>,
    cl: T, method: RatioMethod<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let plain = hardness_ratio_interval(hard, soft, exposure_hard.value(), exposure_soft.value(), cl, method)?;
    let [lo, hi] = hardness_ratio_interval(hard, soft, exposure_hard.value().to_f64(),
        exposure_soft.value().to_f64(), cl.to_f64(), match method {
            RatioMethod::Exact => RatioMethod::Exact,
            RatioMethod::Wilson => RatioMethod::Wilson,
            RatioMethod::Bayes { prior_a, prior_b } => RatioMethod::Bayes {
                prior_a: prior_a.to_f64(), prior_b: prior_b.to_f64(),
            },
        })?;
    let ea = exposure_hard.value().to_f64();
    let eb = exposure_soft.value().to_f64();
    let u = [exposure_hard.std_dev().to_f64(), exposure_soft.std_dev().to_f64()];
    let warning = uncertain::near_limit("exposure_hard", ea, u[0], 0.0, f64::INFINITY)
        .or_else(|| uncertain::near_limit("exposure_soft", eb, u[1], 0.0, f64::INFINITY));
    let make = |v: T, h: f64| {
        let scale = (1.0 - h * h) / 2.0;
        uncertain::finish_masked(v, [-scale / ea, scale / eb], &u, None,
            warning, "hardness deviation out of range", true).map(|r| r.output)
    };
    let [a, b] = plain;
    Ok([make(a, lo)?, make(b, hi)?])
}
