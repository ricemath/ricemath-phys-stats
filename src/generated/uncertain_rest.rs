// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Generated uncertainty forms for scalar and fixed-array results.
use crate::Float;
use crate::numeric_slope::std_devs;
use crate::uncertain::{Measured, Unavailable, Uncertain, UncertainError};

/// [`beta_cdf`](crate::beta::beta_cdf) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::beta_cdf_u(m(0.4, 0.001), m(2.0, 0.005), m(3.0, 0.008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `beta_cdf`; see its entry.
pub fn beta_cdf_u<T: Float>(
    x: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::beta::beta_cdf(x.value(), a.value(), b.value())?;
    let (spread, warning) = std_devs(
        |[x, a, b]: &[f64; 3]| crate::beta::beta_cdf::<f64>(*x, *a, *b).ok().map(|r| [r]),
        &["x", "a", "b"],
        &[x.value().to_f64(), a.value().to_f64(), b.value().to_f64()],
        &[
            x.std_dev().to_f64(),
            a.std_dev().to_f64(),
            b.std_dev().to_f64(),
        ],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`beta_quantile`](crate::beta::beta_quantile) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::beta_quantile_u(m(0.4, 0.001), m(2.0, 0.005), m(3.0, 0.008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `beta_quantile`; see its entry.
pub fn beta_quantile_u<T: Float>(
    p: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::beta::beta_quantile(p.value(), a.value(), b.value())?;
    let (spread, warning) = std_devs(
        |[p, a, b]: &[f64; 3]| {
            crate::beta::beta_quantile::<f64>(*p, *a, *b)
                .ok()
                .map(|r| [r])
        },
        &["p", "a", "b"],
        &[p.value().to_f64(), a.value().to_f64(), b.value().to_f64()],
        &[
            p.std_dev().to_f64(),
            a.std_dev().to_f64(),
            b.std_dev().to_f64(),
        ],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`fc_gauss_acceptance`](crate::fc_gauss::fc_gauss_acceptance) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::fc_gauss_acceptance_u(m(3.0, 0.008), m(0.9, 0.001)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `fc_gauss_acceptance`; see its entry.
pub fn fc_gauss_acceptance_u<T: Float>(
    m: Measured<T>,
    cl: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let plain_result = crate::fc_gauss::fc_gauss_acceptance(m.value(), cl.value())?;
    let (spread, warning) = std_devs(
        |[m, cl]: &[f64; 2]| crate::fc_gauss::fc_gauss_acceptance::<f64>(*m, *cl).ok(),
        &["m", "cl"],
        &[m.value().to_f64(), cl.value().to_f64()],
        &[m.std_dev().to_f64(), cl.std_dev().to_f64()],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let mut out = [Uncertain {
        value: T::ZERO,
        std_dev: T::ZERO,
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`fc_gauss_interval`](crate::fc_gauss::fc_gauss_interval) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::fc_gauss_interval_u(m(3.0, 0.008), m(0.9, 0.001)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `fc_gauss_interval`; see its entry.
pub fn fc_gauss_interval_u<T: Float>(
    x: Measured<T>,
    cl: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let plain_result = crate::fc_gauss::fc_gauss_interval(x.value(), cl.value())?;
    let (spread, warning) = std_devs(
        |[x, cl]: &[f64; 2]| crate::fc_gauss::fc_gauss_interval::<f64>(*x, *cl).ok(),
        &["x", "cl"],
        &[x.value().to_f64(), cl.value().to_f64()],
        &[x.std_dev().to_f64(), cl.std_dev().to_f64()],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let mut out = [Uncertain {
        value: T::ZERO,
        std_dev: T::ZERO,
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`fc_gauss_interval_sigma`](crate::fc_gauss::fc_gauss_interval_sigma) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::fc_gauss_interval_sigma_u(m(6.0, 0.015), m(2.0, 0.005), m(0.9, 0.001)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `fc_gauss_interval_sigma`; see its entry.
pub fn fc_gauss_interval_sigma_u<T: Float>(
    x: Measured<T>,
    sigma: Measured<T>,
    cl: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let plain_result =
        crate::fc_gauss::fc_gauss_interval_sigma(x.value(), sigma.value(), cl.value())?;
    let (spread, warning) = std_devs(
        |[x, sigma, cl]: &[f64; 3]| {
            crate::fc_gauss::fc_gauss_interval_sigma::<f64>(*x, *sigma, *cl).ok()
        },
        &["x", "sigma", "cl"],
        &[
            x.value().to_f64(),
            sigma.value().to_f64(),
            cl.value().to_f64(),
        ],
        &[
            x.std_dev().to_f64(),
            sigma.std_dev().to_f64(),
            cl.std_dev().to_f64(),
        ],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let mut out = [Uncertain {
        value: T::ZERO,
        std_dev: T::ZERO,
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`fraction_interval_bayes`](crate::fraction::fraction_interval_bayes) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::fraction_interval_bayes_u(5, 12, m(0.9, 0.001), m(1.2, 0.003), m(1.4, 0.004)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `fraction_interval_bayes`; see its entry.
pub fn fraction_interval_bayes_u<T: Float>(
    k: u32,
    n: u32,
    cl: Measured<T>,
    prior_a: Measured<T>,
    prior_b: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let plain_result = crate::fraction::fraction_interval_bayes(
        k,
        n,
        cl.value(),
        prior_a.value(),
        prior_b.value(),
    )?;
    let (spread, warning) = std_devs(
        |[cl, prior_a, prior_b]: &[f64; 3]| {
            crate::fraction::fraction_interval_bayes::<f64>(k, n, *cl, *prior_a, *prior_b).ok()
        },
        &["cl", "prior_a", "prior_b"],
        &[
            cl.value().to_f64(),
            prior_a.value().to_f64(),
            prior_b.value().to_f64(),
        ],
        &[
            cl.std_dev().to_f64(),
            prior_a.std_dev().to_f64(),
            prior_b.std_dev().to_f64(),
        ],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let mut out = [Uncertain {
        value: T::ZERO,
        std_dev: T::ZERO,
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`fraction_median_bayes`](crate::fraction::fraction_median_bayes) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::fraction_median_bayes_u(5, 12, m(1.2, 0.003), m(1.4, 0.004)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `fraction_median_bayes`; see its entry.
pub fn fraction_median_bayes_u<T: Float>(
    k: u32,
    n: u32,
    prior_a: Measured<T>,
    prior_b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result =
        crate::fraction::fraction_median_bayes(k, n, prior_a.value(), prior_b.value())?;
    let (spread, warning) = std_devs(
        |[prior_a, prior_b]: &[f64; 2]| {
            crate::fraction::fraction_median_bayes::<f64>(k, n, *prior_a, *prior_b)
                .ok()
                .map(|r| [r])
        },
        &["prior_a", "prior_b"],
        &[prior_a.value().to_f64(), prior_b.value().to_f64()],
        &[prior_a.std_dev().to_f64(), prior_b.std_dev().to_f64()],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`fraction_interval_exact`](crate::fraction::fraction_interval_exact) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::fraction_interval_exact_u(5, 12, m(0.9, 0.001)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `fraction_interval_exact`; see its entry.
pub fn fraction_interval_exact_u<T: Float>(
    k: u32,
    n: u32,
    cl: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let plain_result = crate::fraction::fraction_interval_exact(k, n, cl.value())?;
    let (spread, warning) = std_devs(
        |[cl]: &[f64; 1]| crate::fraction::fraction_interval_exact::<f64>(k, n, *cl).ok(),
        &["cl"],
        &[cl.value().to_f64()],
        &[cl.std_dev().to_f64()],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let mut out = [Uncertain {
        value: T::ZERO,
        std_dev: T::ZERO,
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`fraction_interval_wilson`](crate::fraction::fraction_interval_wilson) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::fraction_interval_wilson_u(5, 12, m(0.9, 0.001)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `fraction_interval_wilson`; see its entry.
pub fn fraction_interval_wilson_u<T: Float>(
    k: u32,
    n: u32,
    cl: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let plain_result = crate::fraction::fraction_interval_wilson(k, n, cl.value())?;
    let (spread, warning) = std_devs(
        |[cl]: &[f64; 1]| crate::fraction::fraction_interval_wilson::<f64>(k, n, *cl).ok(),
        &["cl"],
        &[cl.value().to_f64()],
        &[cl.std_dev().to_f64()],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let mut out = [Uncertain {
        value: T::ZERO,
        std_dev: T::ZERO,
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`onoff_p_bi`](crate::onoff::onoff_p_bi) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::onoff_p_bi_u(15, 20, m(2.0, 0.005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `onoff_p_bi`; see its entry.
pub fn onoff_p_bi_u<T: Float>(
    n_on: u32,
    n_off: u32,
    tau: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::onoff::onoff_p_bi(n_on, n_off, tau.value())?;
    let (spread, warning) = std_devs(
        |[tau]: &[f64; 1]| {
            crate::onoff::onoff_p_bi::<f64>(n_on, n_off, *tau)
                .ok()
                .map(|r| [r])
        },
        &["tau"],
        &[tau.value().to_f64()],
        &[tau.std_dev().to_f64()],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`onoff_z_bi`](crate::onoff::onoff_z_bi) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::onoff_z_bi_u(15, 20, m(2.0, 0.005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `onoff_z_bi`; see its entry.
pub fn onoff_z_bi_u<T: Float>(
    n_on: u32,
    n_off: u32,
    tau: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::onoff::onoff_z_bi(n_on, n_off, tau.value())?;
    let (spread, warning) = std_devs(
        |[tau]: &[f64; 1]| {
            crate::onoff::onoff_z_bi::<f64>(n_on, n_off, *tau)
                .ok()
                .map(|r| [r])
        },
        &["tau"],
        &[tau.value().to_f64()],
        &[tau.std_dev().to_f64()],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation out of range",
        }));
    }

    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}
