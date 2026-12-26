//! The float trait of the crate: the operations that the statistics of counting experiments
//! need, for `f32` and `f64`.
//!
//! Design point P1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so a
//! function gives the same bits on every platform. Small integer constants come from
//! `From<u16>` (exact in both types), for example `T::from(12)`; a count comes from
//! [`Float::from_u32`].

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + From<u16>
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// The full turn 2 pi.
    const TAU: Self;
    /// The square root of 2.
    const SQRT_2: Self;
    /// 1 / sqrt(2).
    const FRAC_1_SQRT_2: Self;
    /// A quiet `NaN`.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v` (`f32`: the rounding of `v` to `f32`).
    /// NaNs keep their sign and high payload bits and become quiet when narrowed.
    fn from_f64(v: f64) -> Self;
    /// The value nearest to the count `n` (exact for `n <= 2^24` in `f32`, always in `f64`).
    fn from_u32(n: u32) -> Self;
    /// The value as `f64` (exact for numbers).
    /// Widened NaNs keep their sign and payload and become quiet.
    fn to_f64(self) -> f64;
    /// The absolute value (libm).
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is `NaN`).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is `NaN`).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The largest integer value not above `self` (libm).
    #[must_use]
    fn floor(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The complementary error function `erfc` (libm).
    #[must_use]
    fn erfc(self) -> Self;
    /// The natural logarithm of the absolute value of the gamma function (libm `lgamma`).
    #[must_use]
    fn ln_gamma(self) -> Self;
    /// True for `NaN`.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor `NaN`.
    fn is_finite(self) -> bool;
}

// Round the binary significand to nearest, with ties to even. The caller supplies
// a shift in 29..=53, so the discarded part and its halfway point fit in u64.
fn round_significand(significand: u64, shift: u64) -> u64 {
    let retained = significand >> shift;
    let discarded = significand & ((1_u64 << shift) - 1);
    let halfway = 1_u64 << (shift - 1);
    retained + u64::from(discarded > halfway || (discarded == halfway && retained & 1 != 0))
}

fn f64_to_f32(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = (bits >> 32) & 0x8000_0000;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let magnitude = if exponent == 0x7ff {
        // Keep the sign and high payload bits, quieting signaling NaNs as a cast does.
        0x7f80_0000 | (fraction >> 29) | if fraction == 0 { 0 } else { 0x0040_0000 }
    } else if exponent > 1150 {
        0x7f80_0000
    } else if exponent < 873 {
        // Smaller than half the least f32 subnormal (including every f64 subnormal).
        0
    } else {
        let significand = (1_u64 << 52) | fraction;
        if exponent < 897 {
            // Subnormals have a fixed 2^-149 unit; rounding can reach MIN_POSITIVE.
            round_significand(significand, 926 - exponent)
        } else {
            // Include the leading bit in the sum so a rounding carry advances the
            // exponent, including from MAX to infinity at the overflow midpoint.
            ((exponent - 897) << 23) + round_significand(significand, 29)
        }
    };
    // Only the low 32 bits are populated. Extract them without a narrowing cast.
    let [_, _, _, _, a, b, c, d] = (sign | magnitude).to_be_bytes();
    f32::from_bits(u32::from_be_bytes([a, b, c, d]))
}

fn f32_to_f64(v: f32) -> f64 {
    if v.is_nan() {
        // Native widening may canonicalize NaNs. Place the sign and payload
        // explicitly so every target matches the quiet, payload-preserving form.
        let bits = u64::from(v.to_bits());
        let sign = (bits & 0x8000_0000) << 32;
        let fraction = (bits & 0x007f_ffff) << 29;
        f64::from_bits(sign | 0x7ff8_0000_0000_0000 | fraction)
    } else {
        f64::from(v)
    }
}

macro_rules! impl_float {
    ($t:ident, $from64:expr, $to64:expr, $abs:path, $floor:path, $sqrt:path, $exp:path,
     $expm1:path, $ln:path, $ln1p:path, $erfc:path, $lgamma:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$t::consts::PI;
            const TAU: Self = core::$t::consts::TAU;
            const SQRT_2: Self = core::$t::consts::SQRT_2;
            const FRAC_1_SQRT_2: Self = core::$t::consts::FRAC_1_SQRT_2;
            const NAN: Self = $t::NAN;
            const INFINITY: Self = $t::INFINITY;
            const EPSILON: Self = $t::EPSILON;
            const MAX: Self = $t::MAX;
            const MIN_POSITIVE: Self = $t::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = $t::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from64(v)
            }
            #[inline]
            fn from_u32(n: u32) -> Self {
                $from64(f64::from(n))
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to64(self)
            }
            #[inline]
            fn abs(self) -> Self {
                $abs(self)
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn floor(self) -> Self {
                $floor(self)
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn erfc(self) -> Self {
                $erfc(self)
            }
            #[inline]
            fn ln_gamma(self) -> Self {
                $lgamma(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                $t::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                $t::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    f64_to_f32,
    f32_to_f64,
    libm::fabsf,
    libm::floorf,
    libm::sqrtf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf,
    libm::erfcf,
    libm::lgammaf
);
impl_float!(
    f64,
    core::convert::identity,
    core::convert::identity,
    libm::fabs,
    libm::floor,
    libm::sqrt,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p,
    libm::erfc,
    libm::lgamma
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::exp_m1(0.0_f64), 0.0));
        assert!(same(Float::ln_1p(0.0_f64), 0.0));
        assert!(same(Float::erfc(0.0_f64), 1.0));
        assert!(same(Float::erfc(0.0_f32), 1.0));
        assert!(same(Float::ln_gamma(1.0_f64), 0.0));
        assert!(same(Float::ln_gamma(2.0_f32), 0.0));
        assert!(same(Float::floor(2.5_f64), 2.0));
        assert!(same(Float::floor(-0.5_f32), -1.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
    }

    #[test]
    fn conversions() {
        assert!(same(<f32 as From<u16>>::from(120), 120.0));
        assert!(same(<f32 as Float>::from_u32(16_777_216), 16_777_216.0));
        assert!(same(<f64 as Float>::from_u32(u32::MAX), 4_294_967_295.0));
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(<f64 as Float>::from_f64(0.1).to_bits(), 0.1_f64.to_bits());
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
    }

    #[test]
    fn conversion_rounding_boundaries() {
        // Given adjacent f32 values, conversion below/at/above their exact f64
        // midpoint must round to nearest, resolving midpoint ties to even.
        for exponent in 0..255_u32 {
            for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe, 0x007f_ffff] {
                let lower_bits = (exponent << 23) | fraction;
                let lower = f64::from(f32::from_bits(lower_bits));
                let upper = if lower_bits == f32::MAX.to_bits() {
                    // The next value in the unbounded f32 format is 2^128.
                    f64::from_bits(1151_u64 << 52)
                } else {
                    f64::from(f32::from_bits(lower_bits + 1))
                };
                let midpoint = lower.midpoint(upper);
                let tie_bits = lower_bits + (lower_bits & 1);
                for (value, expected) in [
                    (lower, lower_bits),
                    (f64::from_bits(midpoint.to_bits() - 1), lower_bits),
                    (midpoint, tie_bits),
                    (f64::from_bits(midpoint.to_bits() + 1), lower_bits + 1),
                ] {
                    for (input, sign) in [(value, 0), (-value, 0x8000_0000)] {
                        assert_eq!(
                            <f32 as Float>::from_f64(input).to_bits(),
                            expected | sign,
                            "input bits: {:016x}",
                            input.to_bits()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn conversion_extremes_and_nan_payloads() {
        // Given values beyond the f32 range, preserve signed zeros/infinities;
        // NaNs retain the high payload bits and become quiet.
        for sign in [0, 1_u64 << 63] {
            for value in [0.0_f64, f64::from_bits(1), f64::MIN_POSITIVE] {
                let input = f64::from_bits(value.to_bits() | sign);
                let output = <f32 as Float>::from_f64(input);
                assert_eq!(f64::from(output).to_bits(), sign);
            }
            for value in [f64::MAX, f64::INFINITY] {
                let input = f64::from_bits(value.to_bits() | sign);
                let output = <f32 as Float>::from_f64(input);
                assert_eq!(f64::from(output).to_bits(), f64::INFINITY.to_bits() | sign);
            }
            for payload in [1, 1_u64 << 29, 1_u64 << 51, (1_u64 << 52) - 1] {
                let input = f64::from_bits(sign | f64::INFINITY.to_bits() | payload);
                let output = <f32 as Float>::from_f64(input);
                // Inspect the f32 bits directly: native widening can discard NaN payloads.
                let expected = (sign >> 32) | 0x7fc0_0000 | (payload >> 29);
                assert_eq!(u64::from(output.to_bits()), expected);
            }
        }
    }

    #[test]
    fn widening_nan_payloads() {
        // Given signed signaling/quiet f32 NaNs, when widened through Float,
        // then the sign and payload survive and the result is quiet.
        for sign in [0, 0x8000_0000_u32] {
            for payload in [1, 0x0040_0000, 0x0040_0001, 0x007f_ffff] {
                let input = core::hint::black_box(f32::from_bits(sign | 0x7f80_0000 | payload));
                let expected =
                    (u64::from(sign) << 32) | 0x7ff8_0000_0000_0000 | (u64::from(payload) << 29);
                assert_eq!(Float::to_f64(input).to_bits(), expected);
            }
        }
    }

    #[test]
    fn constants_and_flags() {
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f32 as Float>::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(<f64 as Float>::TAU, 2.0 * <f64 as Float>::PI));
        assert!(same(<f64 as Float>::SQRT_2, core::f64::consts::SQRT_2));
        assert!(same(
            <f32 as Float>::FRAC_1_SQRT_2,
            core::f32::consts::FRAC_1_SQRT_2
        ));
        assert!(same(<f32 as Float>::MAX, f32::MAX));
        assert!(same(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE));
        assert!(same(<f64 as Float>::EPSILON, f64::EPSILON));
        assert!(same(<f32 as Float>::ZERO + <f32 as Float>::ONE, 1.0));
        assert!(same(Float::min(1.0_f64, 2.0), 1.0));
        assert!(same(Float::max(1.0_f32, 2.0), 2.0));
    }
}
