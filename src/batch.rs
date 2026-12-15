//! Slice APIs with scalar results for each lane. No heap storage is used.

use crate::{Error, Float};
use core::fmt;

mod kernel;

/// An error in the shape of a batch call. Outputs are unchanged on error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice length differs from the length of `n_on`.
    LengthMismatch {
        /// The parameter with the wrong length.
        name: &'static str,
        /// The length of `n_on`.
        expected: usize,
        /// The length of this parameter.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                name,
                expected,
                found,
            } => write!(f, "{name}: expected {expected} lanes, found {found}"),
        }
    }
}

impl core::error::Error for BatchError {}

/// Return the active batch kernel name.
///
/// # Errors
/// None.
///
/// # Usage
/// Use to identify the active implementation.
///
/// # See also
/// [`onoff_profile_b_batch`] runs the kernel.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_phys_stats::batch_kernel(), "scalar");
/// ```
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Profile the on/off background for each lane of the input slices.
///
/// All slices must have the length of `n_on`. Empty slices are accepted.
/// Each output is the exact result of [`crate::onoff_profile_b`] for that lane,
/// including its error. An invalid lane does not stop other lanes.
/// The scalar kernel uses stack chunks of at most 64 lanes.
///
/// # Usage
/// Use for many independent on/off inputs in caller-owned slices.
///
/// # See also
/// [`crate::onoff_profile_b`] defines each lane; [`batch_kernel`] names the kernel.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] for the first wrong length, checked
/// in the order `n_off`, `tau`, `s`, `out`. This leaves all outputs unchanged.
/// Scalar input and calculation errors are stored in their output lanes.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::{onoff_profile_b, onoff_profile_b_batch};
/// let mut out = [Ok(0.0_f64); 2];
/// onoff_profile_b_batch(&[10, 0], &[20, 0], &[2.0, 1.0], &[3.0, 0.0], &mut out)?;
/// assert_eq!(out[0], onoff_profile_b(10, 20, 2.0, 3.0));
/// assert_eq!(out[1], Ok(0.0));
/// # Ok::<(), ricemath_phys_stats::BatchError>(())
/// ```
pub fn onoff_profile_b_batch<T: Float>(
    n_on: &[u32],
    n_off: &[u32],
    tau: &[T],
    s: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    let expected = n_on.len();
    for (name, found) in [
        ("n_off", n_off.len()),
        ("tau", tau.len()),
        ("s", s.len()),
        ("out", out.len()),
    ] {
        if found != expected {
            return Err(BatchError::LengthMismatch {
                name,
                expected,
                found,
            });
        }
    }
    for ((((on, off), t), signal), dst) in n_on
        .chunks(64)
        .zip(n_off.chunks(64))
        .zip(tau.chunks(64))
        .zip(s.chunks(64))
        .zip(out.chunks_mut(64))
    {
        kernel::profile(on, off, t, signal, dst);
    }
    Ok(())
}
