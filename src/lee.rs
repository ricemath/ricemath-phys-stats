//! The look-elsewhere effect: the global p-value of a search over one parameter by the
//! up-crossing bound of Gross and Vitells, its trials factor, and the global p-value of `N`
//! independent trials (Sidak).
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `check_nonneg("q", ..)`,
//! `check_nonneg("n_ref", ..)`, `check_nonneg("q_ref", ..)`. `sidak_p_global`: `p_local`
//! finite and in `[0, 1]` (`crate::error::invalid("p_local", ..)`), `trials` finite and at
//! least 1 (`invalid("trials", ..)`).
//!
//! Mathematics (design point P15 of `PLAN.md`): for a test statistic `q` with one degree of
//! freedom (one-sided, local p-value `p_local = 1 - Phi(sqrt q)`), the global p-value is at
//! most `p_local + E[N(q)]`, the expected number of up-crossings of the level `q`, and
//! `E[N(q)] = n_ref exp(-(q - q_ref) / 2)` from the count `n_ref` at a low reference level
//! `q_ref`. The trials factor is `p_global / p_local`. For `N` independent trials,
//! `p_global = 1 - (1 - p_local)^N`.
//!
//! Method (the fixtures were measured with this operation order):
//!
//! 1. `gross_vitells_p_global`: `p_local = crate::normal::sf(sqrt(q))`,
//!    `e = (q - q_ref) * 0.5`, result `p_local + n_ref * exp(-e)` (not finite:
//!    `Error::NoValue`).
//! 2. `trials_factor`: the value of step 1 (with its checks) divided by `p_local`; when
//!    `p_local` is below `T::MIN_POSITIVE`: `Error::NoValue`; not finite: `Error::NoValue`.
//! 3. `sidak_p_global`: `-exp_m1(trials * ln_1p(-p_local))` (the textbook form
//!    `1 - (1 - p)^N` loses all digits for `p = 1e-12`).
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, `args` = the inputs in the
//! order of the signature (`c.arg(i)`); result vector `[value]`.

use crate::error::{Error, check_nonneg, invalid, no_value};
use crate::float::Float;
use crate::normal::sf;

/// The global p-value and the local p-value, with the checks and the finite test.
fn global_and_local<T: Float>(q: T, n_ref: T, q_ref: T) -> Result<(T, T), Error> {
    check_nonneg("q", q)?;
    check_nonneg("n_ref", n_ref)?;
    check_nonneg("q_ref", q_ref)?;
    let p_local = sf(q.sqrt());
    let e = (q - q_ref) * T::HALF;
    let g = p_local + n_ref * (-e).exp();
    if g.is_finite() {
        Ok((g, p_local))
    } else {
        Err(no_value("global p-value is not finite"))
    }
}

/// Tells you the chance that a peak this high shows up anywhere in your search range. You need it
/// when you scan one parameter, such as a mass.
///
/// The global p-value of a search over one parameter, by the up-crossing bound of Gross and
/// Vitells for one degree of freedom: `Q(sqrt q) + n_ref exp(-(q - q_ref) / 2)`.
///
/// # Usage
///
/// Estimate the look-elsewhere bound for a search over one parameter with one
/// degree of freedom; use [`sidak_p_global`] for independent trials instead.
/// `q` and `q_ref` are finite, nonnegative, dimensionless test-statistic levels;
/// `n_ref` is the finite, nonnegative expected number of up-crossings at `q_ref`.
/// The returned bound is dimensionless and is not clipped to one.
/// Supply a test statistic, not its Gaussian significance, and do not interpret
/// `n_ref` as a number of independent trials.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`"q"`, `"n_ref"`, `"q_ref"`) when an input is not finite or is
/// below 0; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::gross_vitells_p_global;
/// // n_ref = 0 gives the local p-value Q(1).
/// let p = gross_vitells_p_global(1.0_f64, 0.0, 0.0).unwrap();
/// assert!((p - 0.158_655_253_931_457_05).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// [`trials_factor`] divides this bound by the local p-value. For a known number of independent
/// trials, use [`sidak_p_global`]. Take `q` from a fit, or from [`crate::onoff_q`]. To read more,
/// see [look-elsewhere effect](https://en.wikipedia.org/wiki/Look-elsewhere_effect).
///
/// # See also
///
/// [`trials_factor`] divides this bound by the local p-value;
/// [`sidak_p_global`] combines independent trials.
///
/// # References
///
/// Method: `docs/methods/lee.md#gross_vitells_p_global`.
/// Source: Gross and Vitells (2010): the place is in the register; read directly.
pub fn gross_vitells_p_global<T: Float>(q: T, n_ref: T, q_ref: T) -> Result<T, Error> {
    global_and_local(q, n_ref, q_ref).map(|(g, _)| g)
}

/// Tells you how many times larger the global p-value is than the local one. You need it to say how
/// big the look-elsewhere effect is.
///
/// The trials factor `p_global / p_local` of [`gross_vitells_p_global`].
///
/// # Usage
///
/// Express the Gross-Vitells search bound as a multiple of the local p-value;
/// use [`gross_vitells_p_global`] for the bound itself.
/// `q` and `q_ref` are finite, nonnegative, dimensionless test-statistic levels;
/// `n_ref` is the finite, nonnegative expected number of up-crossings at `q_ref`.
/// The result is a dimensionless ratio, not an independent trial count.
/// Use `f64` if the local tail is below the smallest positive normal `f32` value;
/// a vanishing local tail cannot be used as a denominator.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `q`, `n_ref`, or `q_ref` is nonfinite or negative.
/// [`Error::NoValue`] when the global bound is nonfinite, the local p-value is below
/// the type's smallest positive normal value, or their quotient is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::trials_factor;
/// assert_eq!(trials_factor(4.0_f64, 0.0, 1.0), Ok(1.0));
/// ```
///
/// # How it fits
///
/// This function calls [`gross_vitells_p_global`]. For independent trials, [`sidak_p_global`] is
/// the direct choice. See the [look-elsewhere
/// effect](https://en.wikipedia.org/wiki/Look-elsewhere_effect). To read more, see [look-elsewhere
/// effect](https://en.wikipedia.org/wiki/Look-elsewhere_effect).
///
/// # See also
///
/// [`gross_vitells_p_global`] returns the global bound;
/// [`sidak_p_global`] combines a specified number of independent trials.
///
/// # References
///
/// Method: `docs/methods/lee.md#trials_factor`.
/// Source: Gross and Vitells (2010): no locator yet; not read.
pub fn trials_factor<T: Float>(q: T, n_ref: T, q_ref: T) -> Result<T, Error> {
    let (g, p_local) = global_and_local(q, n_ref, q_ref)?;
    if p_local < T::MIN_POSITIVE {
        return Err(no_value("local p-value underflows"));
    }
    let t = g / p_local;
    if t.is_finite() {
        Ok(t)
    } else {
        Err(no_value("trials factor is not finite"))
    }
}

/// Tells you the chance that at least one of several independent trials gives a p-value this small.
/// You need it when you ran a known number of separate tests.
///
/// The global p-value of `trials` independent trials (Sidak):
/// `1 - (1 - p_local)^trials`, computed as `-expm1(trials * ln(1 - p_local))`.
///
/// # Usage
///
/// Combine a local p-value across independent trials; use
/// [`gross_vitells_p_global`] for a search described by up-crossings instead.
/// `p_local` is finite and in `[0, 1]`; `trials` is finite and at least one.
/// Both inputs and the returned global p-value are dimensionless.
/// Do not use this independence formula for correlated trials. Endpoint p-values
/// zero and one are allowed; `trials` is a floating-point input.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"p_local"` not finite or not in `[0, 1]`; `"trials"` not finite
/// or below 1.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::sidak_p_global;
/// let p = sidak_p_global(1e-12_f64, 100.0).unwrap();
/// assert!(((p - 1e-10) / 1e-10).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// For a search over a continuous parameter, use [`gross_vitells_p_global`]. Take `p_local` from
/// [`crate::poisson_sf`] or [`crate::discovery_p_value`]. To read more, see [Sidak
/// correction](https://en.wikipedia.org/wiki/%C5%A0id%C3%A1k_correction).
///
/// # See also
///
/// [`gross_vitells_p_global`] uses an up-crossing bound;
/// [`trials_factor`] gives the ratio of that bound to its local p-value.
///
/// # References
///
/// Method: `docs/methods/lee.md#sidak_p_global`.
/// The definition or the derivation is in the method section.
pub fn sidak_p_global<T: Float>(p_local: T, trials: T) -> Result<T, Error> {
    if !p_local.is_finite() || p_local < T::ZERO || p_local > T::ONE {
        return Err(invalid("p_local", "must be finite and in [0, 1]"));
    }
    if !trials.is_finite() || trials < T::ONE {
        return Err(invalid("trials", "must be finite and at least 1"));
    }
    Ok(-(trials * (-p_local).ln_1p()).exp_m1())
}

include!("lee_u.rs");

#[rustfmt::skip]
#[path = "generated/lee.rs"]
mod forms;
pub use forms::*;
