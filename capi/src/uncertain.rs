//! Shared C-facing support for the optional uncertainty ABI: frozen measured types, note
//! encoding, validation, propagation, seam classification and output handling.
use crate::Fault;
use core::ffi::{CStr, c_char};
use ricemath_phys_stats::Float;

/// A standard deviation is negative, infinite or not a number.
pub const RM_PHYS_STATS_BAD_STD_DEV: i32 = 6;
/// A correlation matrix is not a valid correlation matrix.
pub const RM_PHYS_STATS_BAD_CORRELATION: i32 = 7;
/// Every output is unavailable.
pub const RM_PHYS_STATS_UNAVAILABLE: i32 = 8;
/// Note kind: the output is near a limit.
pub const NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable.
pub const NOTE_UNAVAILABLE: i32 = 2;

/// A measured input (double).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RmPhysStatsMeasured {
    /// Nominal value.
    pub value: f64,
    /// Standard deviation.
    pub std_dev: f64,
}
/// A measured input (float).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RmPhysStatsMeasuredF32 {
    /// Nominal value.
    pub value: f32,
    /// Standard deviation.
    pub std_dev: f32,
}
/// A measured output (double).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RmPhysStatsMeasuredOut {
    /// Value.
    pub value: f64,
    /// Standard deviation.
    pub std_dev: f64,
    /// Encoded note, zero for none.
    pub note: i32,
    /// Always zero.
    pub reserved: i32,
}
/// A measured output (float).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RmPhysStatsMeasuredOutF32 {
    /// Value.
    pub value: f32,
    /// Standard deviation.
    pub std_dev: f32,
    /// Encoded note, zero for none.
    pub note: i32,
}

/// Encode a note: `kind + 256 * (input position + 1)`; `None` means no input.
#[must_use]
pub fn encode_note(kind: i32, input: Option<usize>) -> i32 {
    let position = input
        .and_then(|i| i32::try_from(i).ok())
        .map_or(0, |i| i.saturating_add(1));
    kind.saturating_add(position.saturating_mul(256))
}

const NEAR: [&CStr; 8] = [
    c"near_limit: input 1 is within two standard deviations of a limit",
    c"near_limit: input 2 is within two standard deviations of a limit",
    c"near_limit: input 3 is within two standard deviations of a limit",
    c"near_limit: input 4 is within two standard deviations of a limit",
    c"near_limit: input 5 is within two standard deviations of a limit",
    c"near_limit: input 6 is within two standard deviations of a limit",
    c"near_limit: input 7 is within two standard deviations of a limit",
    c"near_limit: input 8 is within two standard deviations of a limit",
];
const UNAV: [&CStr; 8] = [
    c"unavailable: the output is lost because of input 1",
    c"unavailable: the output is lost because of input 2",
    c"unavailable: the output is lost because of input 3",
    c"unavailable: the output is lost because of input 4",
    c"unavailable: the output is lost because of input 5",
    c"unavailable: the output is lost because of input 6",
    c"unavailable: the output is lost because of input 7",
    c"unavailable: the output is lost because of input 8",
];

/// Return the static, zero-terminated text of a note; zero means no warning.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_phys_stats_note_text(note: i32) -> *const c_char {
    if note == 0 {
        return c"no warning".as_ptr();
    }
    if note < 0 {
        return c"unknown note".as_ptr();
    }
    let position = usize::try_from(note >> 8).unwrap_or(0);
    let (table, bare, other) = match note & 255 {
        NOTE_NEAR_LIMIT => (
            &NEAR,
            c"near_limit: an input is within two standard deviations of a limit",
            c"near_limit: an input above position 8 is near a limit",
        ),
        NOTE_UNAVAILABLE => (
            &UNAV,
            c"unavailable: the output is lost",
            c"unavailable: the output is lost because of an input above position 8",
        ),
        _ => return c"unknown note".as_ptr(),
    };
    if position == 0 {
        return bare.as_ptr();
    }
    position
        .checked_sub(1)
        .and_then(|i| table.get(i))
        .map_or(other, |t| t)
        .as_ptr()
}

fn fault(kind: i32, position: usize, field: &'static str, reason: &'static str) -> Fault {
    let p = i32::try_from(position).unwrap_or(0);
    Fault {
        code: kind.saturating_add(p.saturating_mul(256)),
        field,
        reason,
    }
}

/// Fail with a null-pointer fault for the first null required pointer (positions one-based).
///
/// # Errors
/// The first null pointer.
pub fn check_pointers(nulls: &[(bool, &'static str)]) -> Result<(), Fault> {
    for ((is_null, field), position) in nulls.iter().zip(1_usize..) {
        if *is_null {
            return Err(fault(
                crate::RM_PHYSSTATS_NULL_POINTER,
                position,
                field,
                "the pointer is null",
            ));
        }
    }
    Ok(())
}

/// Check that every standard deviation is finite and not negative.
///
/// # Errors
/// The first bad standard deviation, with its one-based position.
pub fn check_std_devs(std_dev: &[f64], names: &[&'static str]) -> Result<(), Fault> {
    for ((s, name), position) in std_dev.iter().zip(names).zip(1_usize..) {
        if !(s.is_finite() && *s >= 0.0) {
            return Err(fault(
                RM_PHYS_STATS_BAD_STD_DEV,
                position,
                name,
                "std_dev is negative, infinite or NaN",
            ));
        }
    }
    Ok(())
}

/// Check that a nominal value is finite and inside `lo..=hi`.
///
/// # Errors
/// An invalid-input fault at the one-based position.
pub fn check_nominal(
    value: f64,
    lo: f64,
    hi: f64,
    name: &'static str,
    position: usize,
) -> Result<(), Fault> {
    if value.is_finite() && value >= lo && value <= hi {
        Ok(())
    } else {
        Err(fault(
            crate::RM_PHYSSTATS_INVALID_INPUT,
            position,
            name,
            "the nominal value is outside its range",
        ))
    }
}

fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).and_then(|r| r.get(j)).copied().unwrap_or(0.0)
}

const TOL: f64 = 1e-9;

/// Check a correlation matrix: unit diagonal, symmetric, positive semidefinite.
///
/// # Errors
/// A bad-correlation fault at `position` (the one-based parameter position).
pub fn check_correlation<const N: usize>(r: &[[f64; N]; N], position: usize) -> Result<(), Fault> {
    let bad = |reason| {
        Err(fault(
            RM_PHYS_STATS_BAD_CORRELATION,
            position,
            "correlation",
            reason,
        ))
    };
    for i in 0..N {
        let d = at(r, i, i);
        if !(d.is_finite() && (d - 1.0).abs() <= TOL) {
            return bad("must have 1 on the diagonal");
        }
        for j in 0..i {
            let (a, b) = (at(r, i, j), at(r, j, i));
            if !(a.is_finite() && b.is_finite() && (a - b).abs() <= TOL) {
                return bad("must be symmetric");
            }
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = at(r, j, j);
        for k in 0..j {
            d -= at(&l, j, k) * at(&l, j, k);
        }
        if d < -TOL {
            return bad("must be positive semidefinite");
        }
        let root = if d <= TOL { 0.0 } else { Float::sqrt(d) };
        if let Some(c) = l.get_mut(j).and_then(|row| row.get_mut(j)) {
            *c = root;
        }
        for i in (j + 1)..N {
            let mut s = at(r, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            if root > 0.0 {
                if let Some(c) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                    *c = s / root;
                }
            } else if s.abs() > TOL {
                return bad("must be positive semidefinite");
            }
        }
    }
    Ok(())
}

/// Standard deviation of `sum g_i x_i`: the root of the full double sum of gradient
/// products, standard deviation products and correlations. `None` is the identity.
#[must_use]
pub fn std_dev_of<const N: usize>(g: &[f64; N], u: &[f64; N], r: Option<&[[f64; N]; N]>) -> f64 {
    let term = |i: usize| g.get(i).copied().unwrap_or(0.0) * u.get(i).copied().unwrap_or(0.0);
    let mut var = 0.0_f64;
    for i in 0..N {
        for j in 0..N {
            let c = match r {
                Some(m) => at(m, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            var += term(i) * term(j) * c;
        }
    }
    if var > 0.0 { Float::sqrt(var) } else { 0.0 }
}

/// A propagated standard deviation with the unchanged full gradient. Exact inputs
/// (standard deviation zero) keep their derivatives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagation<const N: usize> {
    /// Output standard deviation; zero when every input is exact.
    pub std_dev: f64,
    /// The full gradient.
    pub gradient: [f64; N],
}

/// Propagate input standard deviations through a gradient.
#[must_use]
pub fn propagate<const N: usize>(
    gradient: [f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> Propagation<N> {
    Propagation {
        std_dev: std_dev_of(&gradient, u, r),
        gradient,
    }
}

/// True when the branch quantity is within two standard deviations of its seam.
#[must_use]
pub fn near_seam(gap: f64, branch_std_dev: f64) -> bool {
    gap.abs() <= 2.0 * branch_std_dev
}

/// One side of a seam: the value and full gradient reached from that side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Side<const N: usize> {
    /// Value of the output on this side at the seam.
    pub value: f64,
    /// Full gradient on this side.
    pub gradient: [f64; N],
}

/// The result of a seam test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Seam<const N: usize> {
    /// Fewer than two sides: no seam.
    Clear,
    /// A corner (step at most 1% of the largest side uncertainty): a `near_limit` result.
    Near {
        /// The largest side uncertainty plus the step.
        std_dev: f64,
        /// The gradient of the largest side, scaled so that it gives `std_dev`.
        gradient: [f64; N],
        /// The step.
        step: f64,
    },
    /// A jump: the output is unavailable.
    Jump,
}

/// Compare complete gradients and values of every side combination at a seam.
#[must_use]
pub fn classify_seam<const N: usize>(
    sides: &[Side<N>],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> Seam<N> {
    if sides.len() < 2 {
        return Seam::Clear;
    }
    let mut best: Option<(f64, [f64; N])> = None;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for side in sides {
        let s = std_dev_of(&side.gradient, u, r);
        if !(side.value.is_finite() && s.is_finite() && side.gradient.iter().all(|g| g.is_finite()))
        {
            return Seam::Jump;
        }
        lo = lo.min(side.value);
        hi = hi.max(side.value);
        if best.is_none_or(|(b, _)| s > b) {
            best = Some((s, side.gradient));
        }
    }
    let Some((big, gradient)) = best else {
        return Seam::Clear;
    };
    let step = hi - lo;
    if step > 0.01 * big {
        return Seam::Jump;
    }
    let scale = if big > 0.0 { (big + step) / big } else { 1.0 };
    let mut scaled = gradient;
    for g in &mut scaled {
        *g *= scale;
    }
    Seam::Near {
        std_dev: big + step,
        gradient: scaled,
        step,
    }
}

/// One output after propagation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    /// Value.
    pub value: f64,
    /// Standard deviation.
    pub std_dev: f64,
    /// Encoded note, zero for none.
    pub note: i32,
}

/// An output slot before handling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slot {
    /// A computed output.
    Ready(Item),
    /// A lost output; the input that caused the loss, when known (zero-based).
    Lost(Option<usize>),
}

/// Mark lost outputs with NaN value and standard deviation and an unavailable note.
/// A non-finite ready output counts as lost.
///
/// # Errors
/// An unavailable fault when every output is lost; the caller then writes nothing.
pub fn resolve<const M: usize>(slots: [Slot; M]) -> Result<[Item; M], Fault> {
    let mut any = false;
    let items = slots.map(|slot| match slot {
        Slot::Ready(i) if i.value.is_finite() && i.std_dev.is_finite() => {
            any = true;
            i
        }
        Slot::Ready(_) => lost(None),
        Slot::Lost(input) => lost(input),
    });
    if any {
        Ok(items)
    } else {
        Err(fault(
            RM_PHYS_STATS_UNAVAILABLE,
            0,
            "",
            "every output is unavailable",
        ))
    }
}

fn lost(input: Option<usize>) -> Item {
    Item {
        value: f64::NAN,
        std_dev: f64::NAN,
        note: encode_note(NOTE_UNAVAILABLE, input),
    }
}

/// Convert an item to a double output.
#[must_use]
pub fn out_f64(i: Item) -> RmPhysStatsMeasuredOut {
    RmPhysStatsMeasuredOut {
        value: i.value,
        std_dev: i.std_dev,
        note: i.note,
        reserved: 0,
    }
}

/// Convert an item to a float output.
#[must_use]
pub fn out_f32(i: Item) -> RmPhysStatsMeasuredOutF32 {
    RmPhysStatsMeasuredOutF32 {
        value: <f32 as Float>::from_f64(i.value),
        std_dev: <f32 as Float>::from_f64(i.std_dev),
        note: i.note,
    }
}

/// Widen a float input to a double pair `(value, std_dev)`.
#[must_use]
pub fn in_f32(m: RmPhysStatsMeasuredF32) -> (f64, f64) {
    (Float::to_f64(m.value), Float::to_f64(m.std_dev))
}
