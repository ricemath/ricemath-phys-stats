//! The error type of every function, and the shared input checks.
//!
//! Design point P3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error. A row module writes a check that is not here with
//! [`invalid`], for example
//! `if alpha > T::from(100) { return Err(invalid("alpha", "must be at most 100")); }`.

use core::fmt;

use crate::float::Float;

/// The largest count (`n`, `n_on`, `n_off`) that a function accepts: `10^6`. Counts up to it
/// are exact in `f32` and `f64`.
pub const MAX_COUNT: u32 = 1_000_000;

/// The largest Poisson mean that a function accepts, as an integer: `10^7`.
pub const MAX_MEAN: u32 = 10_000_000;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: `NaN`, infinite, or outside its domain (for example a negative
    /// mean, a confidence level that is not in `(0, 1)`, or a count above [`MAX_COUNT`]).
    InvalidInput {
        /// The name of the argument (for example `"n"`, `"mu"`, `"b"`, `"cl"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example a
    /// p-value that underflows to 0, or a limit above the end of the search).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of the input `name`: [`Error::InvalidInput`] with `reason`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error of valid inputs without a value: [`Error::NoValue`] with `reason`.
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks that `v` is finite (name `name`).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and at least 0 (name `name`).
pub(crate) fn check_nonneg<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be at least 0"))
    }
}

/// Checks that `v` is finite and above 0 (name `name`).
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be above 0"))
    }
}

/// Checks a Poisson mean: finite, at least 0 and at most [`MAX_MEAN`] (name `name`).
pub(crate) fn check_mean<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_nonneg(name, v)?;
    if v <= T::from_u32(MAX_MEAN) {
        Ok(())
    } else {
        Err(invalid(name, "must be at most 1e7"))
    }
}

/// Checks a count: at most [`MAX_COUNT`] (name `name`).
pub(crate) fn check_count(name: &'static str, n: u32) -> Result<(), Error> {
    if n <= MAX_COUNT {
        Ok(())
    } else {
        Err(invalid(name, "must be at most 1e6"))
    }
}

/// Checks a confidence level or a probability in the open interval `(0, 1)` (name `name`).
pub(crate) fn check_level<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v > T::ZERO && v < T::ONE {
        Ok(())
    } else {
        Err(invalid(name, "must be above 0 and below 1"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_count, check_finite, check_level, check_mean, check_nonneg, check_positive,
        invalid, no_value,
    };

    #[test]
    fn checks() {
        assert_eq!(check_finite("q", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("q", f32::NAN),
            Err(Error::InvalidInput { name: "q", .. })
        ));
        assert_eq!(check_nonneg("s", 0.0_f64), Ok(()));
        assert!(check_nonneg("s", -1e-300_f64).is_err());
        assert!(check_nonneg("s", f64::INFINITY).is_err());
        assert_eq!(check_positive("b", 1e-30_f32), Ok(()));
        assert!(check_positive("b", 0.0_f32).is_err());
        assert_eq!(check_mean("mu", 1e7_f64), Ok(()));
        assert!(matches!(
            check_mean("mu", 1.000_000_1e7_f64),
            Err(Error::InvalidInput { name: "mu", .. })
        ));
        assert!(check_mean("mu", f64::NAN).is_err());
    }

    #[test]
    fn counts_levels_and_constructors() {
        assert_eq!(check_count("n", 1_000_000), Ok(()));
        assert!(check_count("n", 1_000_001).is_err());
        assert_eq!(check_level("cl", 0.9_f64), Ok(()));
        for bad in [0.0_f64, 1.0, -0.1, f64::NAN] {
            assert!(matches!(
                check_level("cl", bad),
                Err(Error::InvalidInput { name: "cl", .. })
            ));
        }
        assert_eq!(
            invalid("a", "b"),
            Error::InvalidInput {
                name: "a",
                reason: "b"
            }
        );
        assert_eq!(no_value("c"), Error::NoValue { reason: "c" });
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "mu",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input mu: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
