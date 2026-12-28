//! AVX2 kernels. Each lane does the operations of the scalar code in the same order.
//! No fused multiply-add is used. A lane with a bad input or a non-finite result
//! goes through the scalar function, so errors are the same.
use crate::{Error, Float, MAX_COUNT, onoff_profile_b};
use core::arch::x86_64::{
    _CMP_GE_OQ, _CMP_GT_OQ, _CMP_LE_OQ, _mm_cmpeq_epi32, _mm_loadu_si128, _mm_max_epu32,
    _mm_movemask_epi8, _mm_set1_epi32, _mm256_add_pd, _mm256_add_ps, _mm256_and_pd, _mm256_and_ps,
    _mm256_blendv_pd, _mm256_blendv_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_cvtepi32_pd,
    _mm256_cvtepi32_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_loadu_si256, _mm256_movemask_pd, _mm256_movemask_ps, _mm256_mul_pd, _mm256_mul_ps,
    _mm256_set1_pd, _mm256_set1_ps, _mm256_sqrt_pd, _mm256_sqrt_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

/// True when the processor has AVX2 (checked at run time with std, else at build time).
pub(super) fn available() -> bool {
    #[cfg(feature = "std")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(feature = "std"))]
    {
        cfg!(target_feature = "avx2")
    }
}

/// Run whole groups of lanes; returns the number of lanes done. The caller does the rest.
/// The caller checks `available()`.
pub(super) fn profile<T: Float>(
    on: &[u32],
    off: &[u32],
    tau: &[T],
    s: &[T],
    out: &mut [Result<T, Error>],
) -> usize {
    match size_of::<T>() {
        // SAFETY: the caller checked `available()`, so AVX2 is present.
        8 => unsafe { profile_f64(on, off, cast(tau), cast(s), cast_mut(out)) },
        // SAFETY: as above.
        4 => unsafe { profile_f32(on, off, cast(tau), cast(s), cast_mut(out)) },
        _ => 0,
    }
}

/// View a slice of one float type as another of the same size.
fn cast<A, B>(s: &[A]) -> &[B] {
    if size_of::<A>() != size_of::<B>() || align_of::<A>() != align_of::<B>() {
        return &[];
    }
    // SAFETY: both types have the same size and alignment, and the callers use only
    // `f32` and `f64` (the sealed `Float` types), for which every bit pattern is valid.
    unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<B>(), s.len()) }
}

/// View a mutable slice of one float result type as another of the same size.
fn cast_mut<A, B>(s: &mut [A]) -> &mut [B] {
    if size_of::<A>() != size_of::<B>() || align_of::<A>() != align_of::<B>() {
        return &mut [];
    }
    // SAFETY: both types have the same size and alignment, and the callers use `Result<T, Error>`
    // with `T` and the matching `f32` or `f64` of the same size, so the types are equal.
    unsafe { core::slice::from_raw_parts_mut(s.as_mut_ptr().cast::<B>(), s.len()) }
}

