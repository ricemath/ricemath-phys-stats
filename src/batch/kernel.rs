//! Scalar lane kernel. The scalar function defines the operation order.
use crate::{Error, Float, onoff_profile_b};

pub(super) fn profile<T: Float>(
    on: &[u32],
    off: &[u32],
    tau: &[T],
    s: &[T],
    out: &mut [Result<T, Error>],
) {
    #[cfg(feature = "simd")]
    let done = crate::simd::profile(on, off, tau, s, out);
    #[cfg(not(feature = "simd"))]
    let done = 0;
    let (on, off) = (on.split_at(done).1, off.split_at(done).1);
    let (tau, s) = (tau.split_at(done).1, s.split_at(done).1);
    let out = out.split_at_mut(done).1;
    let mut lanes = [Ok(T::ZERO); 64];
    for ((((&n, &m), &t), &signal), lane) in on.iter().zip(off).zip(tau).zip(s).zip(&mut lanes) {
        *lane = onoff_profile_b(n, m, t, signal);
    }
    for (dst, lane) in out.iter_mut().zip(lanes) {
        *dst = lane;
    }
}
