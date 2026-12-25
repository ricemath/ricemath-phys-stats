// Copyright 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmathphysstats._native_pyo3`.
//!
//! It defines the exception classes of `pyrmathphysstats._errors` (same names, bases, fields and
//! status numbers) and maps each core [`Error`] to the class that the ctypes layer raises for
//! the same C status.
#![forbid(unsafe_code)]

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_phys_stats::Error;

mod functions;
mod keep;

/// C status of an invalid input (`RM_PHYSSTATS_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;
/// C status of a computation without a value (`RM_PHYSSTATS_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// C status of a null pointer (`RM_PHYSSTATS_NULL_POINTER`).
const NULL_POINTER: i32 = 3;
/// C status of a caught panic (`RM_PHYSSTATS_PANIC`).
const PANIC: i32 = 4;
/// C status of an unrecognized core error (`RM_PHYSSTATS_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 5;
/// C status of an absent limit (`RM_PHYSSTATS_ABSENT_LIMIT`).
const ABSENT_LIMIT: i32 = 6;

/// Each subclass of `PhysStatsError`: name, status, second base (if any) and docstring.
const CLASSES: [(&str, i32, Option<Base>, &str); 5] = [
    (
        "InvalidInputError",
        INVALID_INPUT,
        Some(Base::Value),
        "A core argument is outside its domain.",
    ),
    (
        "NoValueError",
        NO_VALUE,
        Some(Base::Arithmetic),
        "The numerical computation has no representable result.",
    ),
    (
        "NullPointerError",
        NULL_POINTER,
        None,
        "A required C pointer is null.",
    ),
    (
        "PanicError",
        PANIC,
        Some(Base::Arithmetic),
        "The C boundary caught a Rust panic.",
    ),
    (
        "UnknownError",
        UNKNOWN_ERROR,
        None,
        "The C boundary returned an unrecognized core error.",
    ),
];

/// A built-in second base class of an exception class.
#[derive(Clone, Copy, Debug)]
enum Base {
    /// `ValueError`.
    Value,
    /// `ArithmeticError`.
    Arithmetic,
}

pyo3::create_exception!(
    pyrmathphysstats._native_pyo3,
    PhysStatsError,
    PyException,
    "A C status with its field, reason, position and optional numeric details."
);

/// The kind name of a status, as `rm_physstats_error_kind_name` of the C library.
fn kind_name(status: i32) -> &'static str {
    match status & 255 {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        NULL_POINTER => "null_pointer",
        PANIC => "panic",
        UNKNOWN_ERROR => "unknown_error",
        ABSENT_LIMIT => "absent_limit",
        _ => "unknown",
    }
}

/// The class name of a status, as `pyrmathphysstats._errors.check` chooses it.
fn class_name(status: i32) -> &'static str {
    let kind = status & 255;
    CLASSES
        .iter()
        .find(|(_, code, _, _)| *code == kind)
        .map_or("UnknownError", |(name, _, _, _)| name)
}

/// The C status and field of a core error, without an argument position.
fn status_of(e: &Error) -> (i32, &'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (INVALID_INPUT, name, reason),
        Error::NoValue { reason } => (NO_VALUE, "", reason),
        _ => (UNKNOWN_ERROR, "", "unknown error"),
    }
}

/// Build the exception of `status` with the fields of the ctypes layer.
fn status_error(m: &Bound<'_, PyModule>, status: i32, field: &str, reason: &str) -> PyErr {
    make_error(m, status, field, reason).unwrap_or_else(|error| error)
}

/// Build the exception, or the error of the attempt to build it.
fn make_error(m: &Bound<'_, PyModule>, status: i32, field: &str, reason: &str) -> PyResult<PyErr> {
    let kind_name = kind_name(status);
    let class = m.getattr(class_name(status))?;
    let value = class.call1((format!("{kind_name}: {field}: {reason}"),))?;
    value.setattr("status", status)?;
    value.setattr("kind", status & 255)?;
    value.setattr("kind_name", kind_name)?;
    value.setattr("name", field)?;
    value.setattr("reason", reason)?;
    let position = status >> 8;
    if position == 0 {
        value.setattr("position", m.py().None())?;
    } else {
        value.setattr("position", position - 1)?;
    }
    Ok(PyErr::from_value(value))
}

/// The Python exception of a core error at the C argument `position` (1-based, 0 if none).
fn core_error(m: &Bound<'_, PyModule>, e: &Error, position: i32) -> PyErr {
    let (kind, field, reason) = status_of(e);
    let status = if kind == INVALID_INPUT {
        kind + 256 * position
    } else {
        kind
    };
    status_error(m, status, field, reason)
}

/// Raise the exception of the C status `status` with `field` and `reason`.
///
/// # Errors
///
/// Always: the exception class that the ctypes layer raises for `status`.
#[pyfunction]
#[pyo3(pass_module)]
fn raise_status(m: &Bound<'_, PyModule>, status: i32, field: &str, reason: &str) -> PyResult<()> {
    Err(status_error(m, status, field, reason))
}

/// Raise the exception of the core error `kind` (`"invalid_input"` or `"no_value"`).
///
/// # Errors
///
/// Always: the exception class that the ctypes layer raises for the C status of the error.
#[pyfunction]
#[pyo3(pass_module, signature = (kind, name, reason, position = 0))]
fn raise_core_error(
    m: &Bound<'_, PyModule>,
    kind: &str,
    name: String,
    reason: String,
    position: i32,
) -> PyResult<()> {
    // The core error holds static text; the two strings live as long as the process.
    let name: &'static str = name.leak();
    let reason: &'static str = reason.leak();
    let error = match kind {
        "invalid_input" => Error::InvalidInput { name, reason },
        "no_value" => Error::NoValue { reason },
        _ => {
            return Err(PyValueError::new_err(format!(
                "unknown core error kind: {kind}"
            )));
        }
    };
    Err(core_error(m, &error, position))
}

/// The module `pyrmathphysstats._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let base = py.get_type::<PhysStatsError>();
    m.add("PhysStatsError", &base)?;
    let type_type = py.get_type::<PyType>();
    let statuses = PyDict::new(py);
    for (name, status, second, doc) in CLASSES {
        let bases = match second {
            None => PyTuple::new(py, [base.clone()])?,
            Some(Base::Value) => PyTuple::new(py, [base.clone(), py.get_type::<PyValueError>()])?,
            Some(Base::Arithmetic) => {
                PyTuple::new(py, [base.clone(), py.get_type::<PyArithmeticError>()])?
            }
        };
        let namespace = PyDict::new(py);
        namespace.set_item("__module__", "pyrmathphysstats._native_pyo3")?;
        namespace.set_item("__doc__", doc)?;
        let class = type_type.call1((name, bases, namespace))?;
        statuses.set_item(status, &class)?;
        m.add(name, class)?;
    }
    m.add("STATUS_CLASSES", statuses)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    functions::register(m)?;
    m.add("NAMES", PyTuple::new(py, functions::NAMES)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
