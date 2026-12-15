//! AVX2 kernels. Each lane does the operations of the scalar code in the same order.
//! No fused multiply-add is used. A lane with a bad input or a non-finite result
//! goes through the scalar function, so errors are the same.
use crate::{Error, Float, MAX_COUNT, onoff_profile_b};
use core::arch::x86_64::{
    __m256, __m256d, _CMP_LE_OQ, _mm_loadu_si128, _mm256_add_pd, _mm256_add_ps, _mm256_blendv_pd,
    _mm256_blendv_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_cvtepi32_pd, _mm256_cvtepi32_ps,
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_loadu_si256,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_sqrt_pd, _mm256_sqrt_ps,
    _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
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
        8 => profile_f64(on, off, tau, s, out),
        4 => profile_f32(on, off, tau, s, out),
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

fn scalar_lanes<T: Float>(
    on: &[u32],
    off: &[u32],
    tau: &[T],
    s: &[T],
    out: &mut [Result<T, Error>],
) {
    for ((((&n, &m), &t), &x), o) in on.iter().zip(off).zip(tau).zip(s).zip(out) {
        *o = onoff_profile_b(n, m, t, x);
    }
}

#[target_feature(enable = "avx2")]
fn counts4(a: &[i32; 4]) -> __m256d {
    // SAFETY: `a` holds 4 `i32` (16 bytes); the load is unaligned.
    let v = unsafe { _mm_loadu_si128(a.as_ptr().cast()) };
    _mm256_cvtepi32_pd(v)
}

#[target_feature(enable = "avx2")]
fn counts8(a: &[i32; 8]) -> __m256 {
    // SAFETY: `a` holds 8 `i32` (32 bytes); the load is unaligned.
    let v = unsafe { _mm256_loadu_si256(a.as_ptr().cast()) };
    _mm256_cvtepi32_ps(v)
}

macro_rules! kernel {
    (
        $driver:ident, $lanes:ident, $f:ty, $n:literal, $counts:ident, $load:ident, $store:ident,
        $set1:ident, $add:ident, $sub:ident, $mul:ident, $div:ident, $sqrt:ident,
        $cmp:ident, $blend:ident
    ) => {
        #[target_feature(enable = "avx2")]
        fn $lanes(on: &[i32; $n], off: &[i32; $n], tau: &[$f; $n], s: &[$f; $n]) -> [$f; $n] {
            // SAFETY: each array holds `$n` lanes of the loaded type; the loads are unaligned.
            let t = unsafe { $load(tau.as_ptr()) };
            // SAFETY: as above.
            let sg = unsafe { $load(s.as_ptr()) };
            let xoff = $counts(off);
            let nn = $add($counts(on), xoff);
            let u = $add($set1(1.0), t);
            let bq = $sub($mul(u, sg), nn);
            let disc = $add($mul(bq, bq), $mul($mul($mul($set1(4.0), u), xoff), sg));
            let r = $sqrt(disc);
            let neg = $div($sub(r, bq), $mul($set1(2.0), u));
            let pos = $div($mul($mul($set1(2.0), xoff), sg), $add(bq, r));
            let mask = $cmp::<_CMP_LE_OQ>(bq, $set1(0.0));
            let res = $blend(pos, neg, mask);
            let mut lanes = [0.0; $n];
            // SAFETY: `lanes` holds `$n` lanes of the stored type; the store is unaligned.
            unsafe { $store(lanes.as_mut_ptr(), res) };
            lanes
        }

        fn $driver<T: Float>(
            on: &[u32],
            off: &[u32],
            tau: &[T],
            s: &[T],
            out: &mut [Result<T, Error>],
        ) -> usize {
            let mut done = 0;
            let chunks = on
                .chunks_exact($n)
                .zip(off.chunks_exact($n))
                .zip(tau.chunks_exact($n))
                .zip(s.chunks_exact($n))
                .zip(out.chunks_exact_mut($n));
            for ((((a, b), c), d), o) in chunks {
                done += $n;
                let (cf, df): (&[$f], &[$f]) = (cast(c), cast(d));
                let ok = a.iter().chain(b).all(|&n| n <= MAX_COUNT)
                    && cf.iter().all(|&t| t.is_finite() && t > 0.0)
                    && df.iter().all(|&x| x.is_finite() && x >= 0.0);
                let ints = |v: &[u32]| -> Option<[i32; $n]> {
                    <[u32; $n]>::try_from(v)
                        .ok()
                        .map(|w| w.map(|n| i32::try_from(n).unwrap_or(0)))
                };
                let (true, Some(ia), Some(ib), Ok(tf), Ok(sf)) = (
                    ok,
                    ints(a),
                    ints(b),
                    <[$f; $n]>::try_from(cf),
                    <[$f; $n]>::try_from(df),
                ) else {
                    scalar_lanes(a, b, c, d, o);
                    continue;
                };
                // SAFETY: `available()` found AVX2 before this driver ran.
                let res = unsafe { $lanes(&ia, &ib, &tf, &sf) };
                let wide: &[T] = cast(&res);
                for ((((&n, &m), &t), &x), (&v, dst)) in
                    a.iter().zip(b).zip(c).zip(d).zip(wide.iter().zip(o))
                {
                    *dst = if v.is_finite() {
                        Ok(v)
                    } else {
                        onoff_profile_b(n, m, t, x)
                    };
                }
            }
            done
        }
    };
}

kernel!(
    profile_f64,
    lanes_f64,
    f64,
    4,
    counts4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_sqrt_pd,
    _mm256_cmp_pd,
    _mm256_blendv_pd
);
kernel!(
    profile_f32,
    lanes_f32,
    f32,
    8,
    counts8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_sqrt_ps,
    _mm256_cmp_ps,
    _mm256_blendv_ps
);
