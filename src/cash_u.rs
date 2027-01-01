// Independent bin-signal deviations with one shared measured exposure ratio.
use crate::uncertain::{self, Measured, Uncertain, UncertainError, Unavailable};

/// W statistic for measured bin signals and a shared measured exposure ratio.
///
/// Counts are exact. `work` has the signal length and receives nominal signals, so the
/// plain function runs without allocation. Signal inputs are independent of each other and tau.
/// At the profiled background, the envelope slopes are `2 (1 - n_on / (s+b))` and
/// `2 (b - n_off / tau)`. Tau's slopes are summed before its deviation is applied.
/// Precision: analytic first-order slopes in f64; the value is the plain result bit for bit.
///
/// # Errors
/// Plain errors, unequal work length, or a nonfinite deviation for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::{cash::wstat_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, 0.01).unwrap();
/// let r = wstat_u(&[10], &[20], m(2.0), &[m(3.0)], &mut [0.0]).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method as `wstat`; see its entry.
pub fn wstat_u<T: Float>(
    on_counts: &[u32], off_counts: &[u32], tau: Measured<T>,
    model_signal: &[Measured<T>], work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    if work.len() != model_signal.len() {
        return Err(invalid("work", "must have the length of model_signal").into());
    }
    for (o, s) in work.iter_mut().zip(model_signal) { *o = s.value(); }
    let value = wstat(on_counts, off_counts, tau.value(), work)?;
    let t = tau.value().to_f64();
    let ut = tau.std_dev().to_f64();
    let mut warning = uncertain::near_limit("tau", t, ut, 0.0, f64::INFINITY);
    let mut spread = 0.0;
    let mut tau_slope = 0.0;
    for ((on, off), s) in on_counts.iter().zip(off_counts).zip(model_signal) {
        let signal = s.value().to_f64();
        let us = s.std_dev().to_f64();
        if ut <= 0.0 && us <= 0.0 { continue; }
        let b = crate::onoff_profile_b(*on, *off, t, signal)?;
        if us > 0.0 {
            let slope = if *on == 0 { 2.0 } else { 2.0 * (1.0 - f64::from(*on) / (signal + b)) };
            spread = libm::hypot(spread, slope * us);
            warning = warning.or_else(|| uncertain::near_limit("model_signal", signal, us, 0.0, f64::INFINITY));
        }
        if ut > 0.0 { tau_slope += 2.0 * (b - f64::from(*off) / t); }
    }
    let std_dev = T::from_f64(libm::hypot(spread, tau_slope * ut));
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable { reason: "W statistic deviation out of range" }));
    }
    Ok(Uncertain { value, std_dev, warning })
}
