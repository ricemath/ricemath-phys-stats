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
        let Self::LengthMismatch {
            name,
            expected,
            found,
        } = self;
        write!(f, "{name}: expected {expected} lanes, found {found}")
    }
}

impl core::error::Error for BatchError {}

/// Names the kernel used by the Rust batch functions.
///
/// Return the active batch kernel name.
///
/// # Errors
/// None.
///
/// # Usage
/// Use to identify the active implementation.
///
/// # How it fits
/// This function names the kernel that [`onoff_profile_b_batch`] uses. To read more, see [Single
/// instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # See also
/// [`onoff_profile_b_batch`] runs the kernel.
///
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_phys_stats::batch_kernel()));
/// ```
///
/// # References
///
/// Method: `docs/methods/batch.md#batch_kernel`.
/// The definition or the derivation is in the method section.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    return crate::simd::kernel_name();
    #[cfg(not(feature = "simd"))]
    "scalar"
}

/// Test hooks.
#[cfg(feature = "simd")]
pub mod testing {
    /// Force the scalar kernel (`true`) or allow the fastest kernel (`false`). For tests.
    ///
    /// # Errors
    /// None.
    ///
    /// # Usage
    /// Use in tests to compare kernels. The setting is global to the process.
    ///
    /// # See also
    /// [`batch_kernel`] names the active kernel.
    ///
    /// # Examples
    /// ```
    /// ricemath_phys_stats::batch::testing::force_scalar_kernel(true);
    /// assert_eq!(ricemath_phys_stats::batch_kernel(), "scalar");
    /// ricemath_phys_stats::batch::testing::force_scalar_kernel(false);
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/batch.md#testingforce_scalar_kernel`.
    /// The definition or the derivation is in the method section.
    #[cfg(feature = "simd")]
    pub fn force_scalar_kernel(force: bool) {
        crate::simd::force_scalar(force);
    }
}

/// Profiles the background for each set of on/off inputs. Each result has the same bits or error as
/// the scalar function.
///
/// Profile the on/off background for each lane of the input slices.
///
/// All slices have the length of `n_on`; empty slices are accepted.
/// Each lane has the bits or error of [`crate::onoff_profile_b`].
/// Invalid lanes do not stop others. Stack chunks hold at most 64 lanes.
///
/// # Usage
/// Use for many independent on/off inputs in caller-owned slices.
///
/// # How it fits
/// Use this function when you have many on/off inputs in slices. For one input, use
/// [`crate::onoff_profile_b`]. Use [`batch_kernel`] to see the active kernel. To read more, see
/// [Single instruction, multiple
/// data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # See also
/// [`crate::onoff_profile_b`] defines each lane; [`batch_kernel`] names the kernel.
///
/// # Errors
/// [`BatchError::LengthMismatch`] leaves outputs unchanged. Lengths are checked
/// in order: `n_off`, `tau`, `s`, `out`. Scalar errors go in their output lanes.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::{onoff_profile_b, onoff_profile_b_batch};
/// let mut out = [Ok(0.0_f64); 2];
/// onoff_profile_b_batch(&[10, 0], &[20, 0], &[2.0, 1.0], &[3.0, 0.0], &mut out)?;
/// assert_eq!(out[0], onoff_profile_b(10, 20, 2.0, 3.0));
/// # Ok::<(), ricemath_phys_stats::BatchError>(())
/// ```
///
/// # References
///
/// Same method as `onoff_profile_b`; see its entry.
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

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
