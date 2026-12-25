// Copyright 2026 Kevin J. Rice
//! The public functions of the ctypes package, as pyo3 functions.
//!
//! Each function has the name, the parameter names and the f64 and `_f32` forms of the ctypes
//! package (`pyrmathphysstats._functions`). The rows follow the source modules of the core crate in
//! the order of the C ABI table. The pure math runs with the GIL released: pyo3 0.30 names
//! `allow_threads` as `Python::detach`.

use core::panic::AssertUnwindSafe;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyTuple};
use ricemath_phys_stats::Error;

use crate::{PANIC, core_error, status_error};

/// The largest count plus one: the ctypes layer accepts `0 <= value < 2**32`.
const COUNT_END: f64 = 4_294_967_296.0;

/// Convert a count argument as the ctypes layer does, or raise its `ValueError`.
fn count(name: &str, value: &Bound<'_, PyAny>) -> PyResult<u32> {
    let invalid = || PyValueError::new_err(format!("{name} must be a uint32 integer"));
    if value.is_instance_of::<PyFloat>() {
        let x: f64 = value.extract()?;
        return if x.is_finite() && x.fract() == 0.0 && (0.0..COUNT_END).contains(&x) {
            // A whole float becomes the Python int of the ctypes layer.
            value
                .call_method0("__int__")?
                .extract::<u32>()
                .map_err(|_| invalid())
        } else {
            Err(invalid())
        };
    }
    if value.is_instance_of::<pyo3::types::PyInt>() {
        return value.extract::<u32>().map_err(|_| invalid());
    }
    Err(invalid())
}

/// Run the pure math with the GIL released and map a core error or a panic to its exception.
fn call<T: Send>(
    m: &Bound<'_, PyModule>,
    params: &[&str],
    math: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    match m
        .py()
        .detach(|| std::panic::catch_unwind(AssertUnwindSafe(math)))
    {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => {
            let position = match &error {
                Error::InvalidInput { name, .. } => params
                    .iter()
                    .zip(1_i32..)
                    .find(|(param, _)| *param == name)
                    .map_or(0, |(_, position)| position),
                _ => 0,
            };
            Err(core_error(m, &error, position))
        }
        Err(_) => Err(status_error(
            m,
            PANIC,
            "",
            "the library had an internal error",
        )),
    }
}

/// A core result as the Python value of the ctypes layer: a number, or a tuple for an array.
trait Output {
    /// The Python value.
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>>;
}

impl Output for f64 {
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(PyFloat::new(py, self).into_any().unbind())
    }
}

impl Output for f32 {
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        f64::from(self).output(py)
    }
}

impl Output for u32 {
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(self.into_pyobject(py)?.into_any().unbind())
    }
}

impl<const N: usize> Output for [f64; N] {
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(PyTuple::new(py, self)?.into_any().unbind())
    }
}

impl<const N: usize> Output for [f32; N] {
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        self.map(f64::from).output(py)
    }
}

impl<const N: usize> Output for [u32; N] {
    fn output(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(PyTuple::new(py, self)?.into_any().unbind())
    }
}

/// Convert one argument of the kind `real` or `count` to the float type of the form.
macro_rules! input {
    (real, f64, $p:ident) => {
        $p.extract::<f64>()?
    };
    (real, f32, $p:ident) => {
        // pyo3 rounds the Python float to the nearest f32, as `ctypes.c_float` does.
        $p.extract::<f32>()?
    };
    (count, $t:ty, $p:ident) => {
        count(stringify!($p), $p)?
    };
}

/// One pyo3 function: the form `$t` of the core function `$core`.
macro_rules! form {
    ($doc:literal, $name:ident, $t:tt, $core:ident, ($($p:ident: $kind:ident),*)) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($p),*))]
        fn $name(m: &Bound<'_, PyModule>, $($p: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $(let $p = input!($kind, $t, $p);)*
            call(m, &[$(stringify!($p)),*], move || ricemath_phys_stats::$core($($p),*))?
                .output(m.py())
        }
    };
}

/// Each row makes the f64 and the `_f32` function, the table of names and `register`.
macro_rules! exports {
    ($($doc:literal, $f64:ident, $f32:ident, ($($p:ident: $kind:ident),*);)*) => {
        $(
            form!($doc, $f64, f64, $f64, ($($p: $kind),*));
            form!($doc, $f32, f32, $f64, ($($p: $kind),*));
        )*

        /// The public function names in the order of the ctypes package.
        pub(crate) const NAMES: &[&str] = &[$(stringify!($f64), stringify!($f32)),*];

        /// Add every function to the module.
        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($f64, m)?)?;
                m.add_function(wrap_pyfunction!($f32, m)?)?;
            )*
            Ok(())
        }
    };
}

exports! {
    // Source module asimov.
    "Median discovery significance in Gaussian standard deviations.", asimov_discovery_z, asimov_discovery_z_f32, (s: real, b: real);
    "Median discovery significance with background uncertainty.", asimov_discovery_z_unc, asimov_discovery_z_unc_f32, (s: real, b: real, sigma_b: real);
    "Median exclusion significance.", asimov_exclusion_z, asimov_exclusion_z_f32, (s: real, b: real);
    // Source module normal.
    "Standard normal upper tail.", normal_sf, normal_sf_f32, (z: real);
    "Standard normal distribution function.", normal_cdf, normal_cdf_f32, (z: real);
    "One-sided Gaussian significance of a p-value.", z_from_p, z_from_p_f32, (p: real);
    // Source module asymptotic.
    "Half-chi-square p-value and significance, as (p, z).", p_value_from_q, p_value_from_q_f32, (q: real);
    "Boundary-adjusted p-value and significance, as (p, z).", p_value_q_tilde, p_value_q_tilde_f32, (q: real, mu_over_sigma: real);
    "Asymptotic CLs ratio.", cls_from_q, cls_from_q_f32, (q: real, q_asimov: real);
    "Expected asymptotic CLs upper limit.", expected_cls_limit, expected_cls_limit_f32, (sigma: real, cl: real, n_sigma: real);
    // Source module look-elsewhere.
    "Gross-Vitells global p-value bound.", gross_vitells_p_global, gross_vitells_p_global_f32, (q: real, n_ref: real, q_ref: real);
    "Gross-Vitells trials factor.", trials_factor, trials_factor_f32, (q: real, n_ref: real, q_ref: real);
    "Sidak global p-value.", sidak_p_global, sidak_p_global_f32, (p_local: real, trials: real);
    // Source module onoff.
    "Signed Li-Ma on/off significance.", li_ma_z, li_ma_z_f32, (n_on: count, n_off: count, alpha: real);
    "Profiled background of the on/off model.", onoff_profile_b, onoff_profile_b_f32, (n_on: count, n_off: count, tau: real, s: real);
    "On/off profile likelihood-ratio statistic.", onoff_q, onoff_q_f32, (n_on: count, n_off: count, tau: real, s: real);
    // Source module poisson.
    "Poisson probability mass.", poisson_pmf, poisson_pmf_f32, (n: count, mu: real);
    "Poisson distribution function.", poisson_cdf, poisson_cdf_f32, (n: count, mu: real);
    "Poisson upper tail above n.", poisson_sf, poisson_sf_f32, (n: count, mu: real);
    // Source module cls.
    "CLs values, as three values.", cls_values, cls_values_f32, (n: count, s: real, b: real);
    "CLs upper limit on the signal.", cls_upper_limit, cls_upper_limit_f32, (n: count, b: real, cl: real);
    "Expected CLs limits, as five values.", cls_expected_limits, cls_expected_limits_f32, (b: real, cl: real);
    // Source module discovery.
    "Counting discovery p-value and significance, as (p, z).", discovery_p_value, discovery_p_value_f32, (n: count, b: real);
    "Likelihood-ratio discovery significance.", lr_discovery_z, lr_discovery_z_f32, (n: count, b: real);
    "Smallest count that reaches the significance.", discovery_count, discovery_count_f32, (b: real, z: real);
    // Source module feldman_cousins.
    "Feldman-Cousins acceptance region, as two counts.", fc_acceptance, fc_acceptance_f32, (mu: real, b: real, cl: real);
    "Feldman-Cousins interval, as two values.", fc_interval, fc_interval_f32, (n: count, b: real, cl: real, step: real, mu_max: real);
    // Source module limits.
    "Classical Poisson upper limit.", upper_limit, upper_limit_f32, (n: count, cl: real);
    "Classical Poisson lower limit.", lower_limit, lower_limit_f32, (n: count, cl: real);
    "Central Poisson interval, as two values.", central_interval, central_interval_f32, (n: count, cl: real);
    // Source modules onoff and fc_gauss.
    "Binomial on/off p-value.", onoff_p_bi, onoff_p_bi_f32, (n_on: count, n_off: count, tau: real);
    "Binomial on/off significance.", onoff_z_bi, onoff_z_bi_f32, (n_on: count, n_off: count, tau: real);
    "Gaussian Feldman-Cousins acceptance range, as two values.", fc_gauss_acceptance, fc_gauss_acceptance_f32, (m: real, cl: real);
    "Gaussian Feldman-Cousins interval, as two values.", fc_gauss_interval, fc_gauss_interval_f32, (x: real, cl: real);
    "Gaussian Feldman-Cousins interval for a standard deviation, as two values.", fc_gauss_interval_sigma, fc_gauss_interval_sigma_f32, (x: real, sigma: real, cl: real);
}
