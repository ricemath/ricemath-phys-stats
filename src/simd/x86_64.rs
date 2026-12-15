//! AVX2 kernels. Each lane does the operations of the scalar code in the same order.
//! No fused multiply-add is used.
use crate::{Error, Float, MAX_COUNT, onoff_profile_b};
use core::arch::x86_64::{
    __m256d, __m256i, _mm_loadu_si128, _mm_set1_epi32, __m128i, _mm256_add_pd, _mm256_blendv_pd,
    _mm256_cmp_pd, _mm256_cvtepi32_pd, _mm256_cvtepi32_ps, _mm256_div_pd, _mm256_loadu_pd,
    _mm256_loadu_ps, _mm256_loadu_si256, _mm256_mul_pd, _mm256_set1_pd, _mm256_sqrt_pd,
    _mm256_storeu_pd, _mm256_sub_pd, _CMP_LE_OQ,
};
