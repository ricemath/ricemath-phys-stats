//! SIMD kernels of the batch functions. The scalar kernels are the reference.
use crate::{Error, Float};

#[cfg(target_arch = "x86_64")]
mod x86_64;

/// True when the test hook forces the scalar kernel.
static FORCE_SCALAR: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, core::sync::atomic::Ordering::Relaxed);
}

fn forced() -> bool {
    FORCE_SCALAR.load(core::sync::atomic::Ordering::Relaxed)
}

/// The name of the kernel that runs now.
pub(crate) fn kernel_name() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    if !forced() && x86_64::available() {
        return "avx2";
    }
    "scalar"
}

/// Run the SIMD kernel on one chunk; false means nothing was written.
pub(crate) fn profile<T: Float>(
    on: &[u32],
    off: &[u32],
    tau: &[T],
    s: &[T],
    out: &mut [Result<T, Error>],
) -> bool {
    #[cfg(target_arch = "x86_64")]
    if !forced() && x86_64::available() {
        return x86_64::profile(on, off, tau, s, out);
    }
    let _ = (on, off, tau, s, out);
    false
}
