//! Checked conversion of C integer and ratio input numbers.
use ricemath_phys_stats::{Error, ExactNumber, Fraction};

/// An exact signed ratio at the C boundary. A zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmRatio {
    /// Signed numerator.
    pub num: i64,
    /// Signed denominator.
    pub den: i64,
}

pub(super) fn input(value: RmRatio, name: &'static str) -> Result<f64, Error> {
    let invalid = || Error::InvalidInput {
        name,
        reason: "must be a ratio with nonzero denominator and no rounded integer",
    };
    let fraction = Fraction::new(i128::from(value.num), i128::from(value.den))
        .ok_or_else(invalid)?;
    if fraction.denom() == 1 {
        let size = fraction.numer().unsigned_abs();
        if 128 - size.leading_zeros() > 53 + size.trailing_zeros() {
            return Err(invalid());
        }
    }
    fraction.to_f64().ok_or_else(invalid)
}
