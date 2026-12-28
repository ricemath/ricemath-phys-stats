//! AVX2 kernels. Each lane does the operations of the scalar code in the same order.
//! No fused multiply-add is used. A lane with a bad input or a non-finite result
//! goes through the scalar function, so errors are the same.
use crate::{Error, Float, MAX_COUNT, onoff_profile_b};
use core::arch::x86_64::{
    __m256, __m256d, _CMP_GE_OQ, _CMP_GT_OQ, _CMP_LE_OQ, _mm_cmpeq_epi32, _mm_loadu_si128,
    _mm_max_epu32, _mm_movemask_epi8, _mm_set1_epi32, _mm256_add_pd, _mm256_add_ps,
    _mm256_and_pd, _mm256_and_ps, _mm256_andnot_pd, _mm256_andnot_ps, _mm256_blendv_pd,
    _mm256_blendv_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_cmpeq_epi32, _mm256_cvtepi32_pd,
    _mm256_cvtepi32_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_loadu_si256, _mm256_max_epu32, _mm256_movemask_epi8, _mm256_movemask_pd,
    _mm256_movemask_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_epi32, _mm256_set1_pd,
    _mm256_set1_ps, _mm256_sqrt_pd, _mm256_sqrt_ps, _mm256_storeu_pd, _mm256_storeu_ps,
    _mm256_sub_pd, _mm256_sub_ps,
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


/// Load 4 counts of each input; returns whether all are at most `MAX_COUNT`, and both as `f64`.
///
/// # Safety
/// Both pointers must point to 4 readable `u32`; the processor must have AVX2.
#[target_feature(enable = "avx2")]
unsafe fn counts4(a: *const u32, b: *const u32) -> (bool, __m256d, __m256d) {
    // SAFETY: the caller gives 4 readable `u32` for each pointer; the loads are unaligned.
    let (va, vb) = unsafe { (_mm_loadu_si128(a.cast()), _mm_loadu_si128(b.cast())) };
    let m = _mm_set1_epi32(MAX_COUNT as i32);
    let ea = _mm_cmpeq_epi32(_mm_max_epu32(va, m), m);
    let eb = _mm_cmpeq_epi32(_mm_max_epu32(vb, m), m);
    let ok = _mm_movemask_epi8(ea) == 0xFFFF && _mm_movemask_epi8(eb) == 0xFFFF;
    (ok, _mm256_cvtepi32_pd(va), _mm256_cvtepi32_pd(vb))
}

/// Load 8 counts of each input; returns whether all are at most `MAX_COUNT`, and both as `f32`.
///
/// # Safety
/// Both pointers must point to 8 readable `u32`; the processor must have AVX2.
#[target_feature(enable = "avx2")]
unsafe fn counts8(a: *const u32, b: *const u32) -> (bool, __m256, __m256) {
    // SAFETY: the caller gives 8 readable `u32` for each pointer; the loads are unaligned.
    let (va, vb) = unsafe { (_mm256_loadu_si256(a.cast()), _mm256_loadu_si256(b.cast())) };
    let m = _mm256_set1_epi32(MAX_COUNT as i32);
    let ea = _mm256_cmpeq_epi32(_mm256_max_epu32(va, m), m);
    let eb = _mm256_cmpeq_epi32(_mm256_max_epu32(vb, m), m);
    let ok = _mm256_movemask_epi8(ea) == -1 && _mm256_movemask_epi8(eb) == -1;
    (ok, _mm256_cvtepi32_ps(va), _mm256_cvtepi32_ps(vb))
}

macro_rules! kernel {
    (
        $name:ident, $f:ty, $n:literal, $full:literal, $counts:ident, $load:ident, $store:ident,
        $set1:ident, $add:ident, $sub:ident, $mul:ident, $div:ident, $sqrt:ident,
        $cmp:ident, $blend:ident, $and:ident, $andnot:ident, $mask:ident
    ) => {
        /// One kernel with the full loop inside; whole groups only. Returns the lanes done.
        ///
        /// # Safety
        /// The processor must have AVX2.
        #[target_feature(enable = "avx2")]
        unsafe fn $name(
            on: &[u32],
            off: &[u32],
            tau: &[$f],
            s: &[$f],
            out: &mut [Result<$f, Error>],
        ) -> usize {
            let len = on.len().min(off.len()).min(tau.len()).min(s.len()).min(out.len());
            let groups = len / $n;
            let zero = $set1(0.0);
            let big = $set1(<$f>::MAX);
            let sign = $set1(-0.0);
            let (one, two, four) = ($set1(1.0), $set1(2.0), $set1(4.0));
            for g in 0..groups {
                let k = g * $n;
                let (oa, ob) = (&on[k..k + $n], &off[k..k + $n]);
                let (ot, os) = (&tau[k..k + $n], &s[k..k + $n]);
                let dst = &mut out[k..k + $n];
                // SAFETY: each slice above holds `$n` elements of the loaded type.
                let (cok, ca, xoff) = unsafe { $counts(oa.as_ptr(), ob.as_ptr()) };
                // SAFETY: as above; the loads are unaligned.
                let (t, sg) = unsafe { ($load(ot.as_ptr()), $load(os.as_ptr())) };
                // tau finite and > 0, s finite and >= 0; a NaN fails every compare.
                let ok = $and(
                    $and($cmp::<_CMP_GT_OQ>(t, zero), $cmp::<_CMP_LE_OQ>(t, big)),
                    $and($cmp::<_CMP_GE_OQ>(sg, zero), $cmp::<_CMP_LE_OQ>(sg, big)),
                );
                if !cok || $mask(ok) != $full {
                    for j in 0..$n {
                        dst[j] = onoff_profile_b(oa[j], ob[j], ot[j], os[j]);
                    }
                    continue;
                }
                let nn = $add(ca, xoff);
                let u = $add(one, t);
                let bq = $sub($mul(u, sg), nn);
                let disc = $add($mul(bq, bq), $mul($mul($mul(four, u), xoff), sg));
                let r = $sqrt(disc);
                let neg = $div($sub(r, bq), $mul(two, u));
                let pos = $div($mul($mul(two, xoff), sg), $add(bq, r));
                let res = $blend(pos, neg, $cmp::<_CMP_LE_OQ>(bq, zero));
                // A result is finite when its absolute value is at most MAX (NaN fails).
                let fin = $cmp::<_CMP_LE_OQ>($andnot(sign, res), big);
                let mut lanes = [0.0; $n];
                // SAFETY: `lanes` holds `$n` elements of the stored type; the store is unaligned.
                unsafe { $store(lanes.as_mut_ptr(), res) };
                if $mask(fin) == $full {
                    for j in 0..$n {
                        dst[j] = Ok(lanes[j]);
                    }
                } else {
                    for j in 0..$n {
                        dst[j] = if lanes[j].is_finite() {
                            Ok(lanes[j])
                        } else {
                            onoff_profile_b(oa[j], ob[j], ot[j], os[j])
                        };
                    }
                }
            }
            groups * $n
        }
    };
}

kernel!(
    profile_f64, f64, 4, 0xF, counts4, _mm256_loadu_pd, _mm256_storeu_pd, _mm256_set1_pd,
    _mm256_add_pd, _mm256_sub_pd, _mm256_mul_pd, _mm256_div_pd, _mm256_sqrt_pd, _mm256_cmp_pd,
    _mm256_blendv_pd, _mm256_and_pd, _mm256_andnot_pd, _mm256_movemask_pd
);
kernel!(
    profile_f32, f32, 8, 0xFF, counts8, _mm256_loadu_ps, _mm256_storeu_ps, _mm256_set1_ps,
    _mm256_add_ps, _mm256_sub_ps, _mm256_mul_ps, _mm256_div_ps, _mm256_sqrt_ps, _mm256_cmp_ps,
    _mm256_blendv_ps, _mm256_and_ps, _mm256_andnot_ps, _mm256_movemask_ps
);
