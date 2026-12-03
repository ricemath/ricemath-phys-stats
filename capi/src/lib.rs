//! Stateless C bindings for physics counting statistics.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_phys_stats::Error;

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_PHYSSTATS_OK: i32 = 0;
/// A core `Error::InvalidInput`.
pub const RM_PHYSSTATS_INVALID_INPUT: i32 = 1;
/// A core `Error::NoValue`.
pub const RM_PHYSSTATS_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_PHYSSTATS_NULL_POINTER: i32 = 3;
/// The library caught a panic.
pub const RM_PHYSSTATS_PANIC: i32 = 4;
/// An unrecognized core error.
pub const RM_PHYSSTATS_UNKNOWN_ERROR: i32 = 5;
/// The expected integer is present.
pub const RM_PHYSSTATS_DETAIL_EXPECTED: u32 = 1;
/// The found integer is present.
pub const RM_PHYSSTATS_DETAIL_FOUND: u32 = 2;
/// The index is present.
pub const RM_PHYSSTATS_DETAIL_INDEX: u32 = 4;
/// The expected floating value is present.
pub const RM_PHYSSTATS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found floating value is present.
pub const RM_PHYSSTATS_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned details; unset number fields and unused text bytes are zero.
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct RmPhysstatsErrorDetail {
    /// The full return code.
    pub code: i32,
    /// A mask of populated number fields.
    pub set: u32,
    /// The expected integer.
    pub expected: u64,
    /// The found integer.
    pub found: u64,
    /// The failing index.
    pub index: u64,
    /// The expected floating value.
    pub expected_value: f64,
    /// The found floating value.
    pub found_value: f64,
    /// Zero-terminated UTF-8 argument name.
    pub field: [c_char; 32],
    /// Zero-terminated UTF-8 explanation.
    pub reason: [c_char; 128],
}
impl RmPhysstatsErrorDetail {
    fn zero() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
}

/// A stateless description of a failed call.
#[derive(Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
impl Fault {
    /// Build zero-filled caller details, truncating text at UTF-8 boundaries.
    #[must_use]
    pub fn detail(&self) -> RmPhysstatsErrorDetail {
        let mut detail = RmPhysstatsErrorDetail::zero();
        detail.code = self.code;
        text(&mut detail.field, self.field);
        text(&mut detail.reason, self.reason);
        detail
    }
}
fn text<const N: usize>(out: &mut [c_char; N], value: &str) {
    let mut end = value.len().min(N.saturating_sub(1));
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in out.iter_mut().zip(value.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}

/// Encode a core error with the first matching C parameter position.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    fault_of(e, params).code
}
/// Describe a core error; each parameter lists its core argument names.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    match e {
        Error::InvalidInput { name, reason } => {
            let position = params
                .iter()
                .zip(1_i32..)
                .find(|(names, _)| names.contains(name));
            Fault {
                code: RM_PHYSSTATS_INVALID_INPUT + position.map_or(0, |(_, p)| 256 * p),
                field: name,
                reason,
            }
        }
        Error::NoValue { reason } => Fault {
            code: RM_PHYSSTATS_NO_VALUE,
            field: "",
            reason,
        },
        _ => Fault {
            code: RM_PHYSSTATS_UNKNOWN_ERROR,
            field: "",
            reason: "unknown error",
        },
    }
}
fn run<T>(
    nulls: &[(bool, &'static str)],
    params: &[&[&str]],
    call: impl FnOnce() -> Result<T, Error>,
) -> Result<T, Fault> {
    for ((is_null, field), position) in nulls.iter().zip(1_i32..) {
        if *is_null {
            return Err(Fault {
                code: RM_PHYSSTATS_NULL_POINTER + 256 * position,
                field,
                reason: "the pointer is null",
            });
        }
    }
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
            code: RM_PHYSSTATS_PANIC,
            field: "",
            reason: "the library had an internal error",
        })?;
    #[cfg(not(feature = "std"))]
    let result = call();
    result.map_err(|e| fault_of(&e, params))
}
unsafe fn put<T>(result: Result<(*mut T, T), Fault>) -> Result<(), Fault> {
    let (out, value) = result?;
    // SAFETY: The export checked null; its caller guarantees writable, aligned output storage.
    unsafe {
        out.write(value);
    }
    Ok(())
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmPhysstatsErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| RmPhysstatsErrorDetail::zero());
    let code = value.code;
    if !detail.is_null() {
        // SAFETY: The export's caller guarantees writable, aligned detail storage when non-null.
        unsafe {
            detail.write(value);
        }
    }
    code
}

macro_rules! abi {
    (real, $t:ty) => { $t };
    (output, $t:ty) => { *mut $t };
}
macro_rules! null {
    ($p:ident, real) => {
        (false, stringify!($p))
    };
    ($p:ident, output) => {
        ($p.is_null(), stringify!($p))
    };
}
macro_rules! names {
    ($p:ident, $kind:ident) => {
        &[stringify!($p)]
    };
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, ($($p:ident: $kind:ident),*), $body:block) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and writable for their types. Output and detail
        /// storage must not overlap. The optional last argument `detail` may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f64($($p: abi!($kind, f64),)* detail: *mut RmPhysstatsErrorDetail) -> i32 {
            let result = run(&[$(null!($p, $kind)),*], &[$(names!($p, $kind)),*], || $body);
            // SAFETY: Required pointers were checked; the caller guarantees valid output storage.
            let result = unsafe { put(result) };
            // SAFETY: The caller guarantees valid detail storage or a null pointer.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and writable for their types. Output and detail
        /// storage must not overlap. The optional last argument `detail` may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32($($p: abi!($kind, f32),)* detail: *mut RmPhysstatsErrorDetail) -> i32 {
            let result = run(&[$(null!($p, $kind)),*], &[$(names!($p, $kind)),*], || $body);
            // SAFETY: Required pointers were checked; the caller guarantees valid output storage.
            let result = unsafe { put(result) };
            // SAFETY: The caller guarantees valid detail storage or a null pointer.
            unsafe { finish(result, detail) }
        }
    };
}

/// Extract the low-byte error kind from a return code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_physstats_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static, zero-terminated name of an error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_physstats_error_kind_name(code: i32) -> *const c_char {
    match rm_physstats_error_kind(code) {
        RM_PHYSSTATS_OK => c"ok".as_ptr(),
        RM_PHYSSTATS_INVALID_INPUT => c"invalid_input".as_ptr(),
        RM_PHYSSTATS_NO_VALUE => c"no_value".as_ptr(),
        RM_PHYSSTATS_NULL_POINTER => c"null_pointer".as_ptr(),
        RM_PHYSSTATS_PANIC => c"panic".as_ptr(),
        RM_PHYSSTATS_UNKNOWN_ERROR => c"unknown_error".as_ptr(),
        _ => c"unknown".as_ptr(),
    }
}
static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
/// Return the static, zero-terminated C library version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_physstats_version() -> *const c_char {
    VERSION.as_ptr().cast()
}

export!("Median discovery significance in Gaussian standard deviations.", rm_physstats_asimov_discovery_z, rm_physstats_asimov_discovery_z_f32, (s: real, b: real, out: output), {
    ricemath_phys_stats::asimov_discovery_z(s, b).map(|value| (out, value))
});

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! boundary_test {
        ($test:ident, $ty:ty, $export:ident, $fixtures:literal) => {
            #[test]
            fn $test() {
                let row = include_str!($fixtures)
                    .lines()
                    .find(|line| {
                        line.starts_with("asimov_discovery_z\t")
                            && line.split('\t').nth(4) == Some("-")
                    })
                    .unwrap();
                let args = row.split('\t').nth(2).unwrap();
                let mut args = args.split(',');
                let s: $ty = args.next().unwrap().trim().parse().unwrap();
                let b: $ty = args.next().unwrap().trim().parse().unwrap();
                let expected = ricemath_phys_stats::asimov_discovery_z(s, b).unwrap();
                let mut out: $ty = -17.0;
                let mut detail = fault_of(&Error::NoValue { reason: "old" }, &[]).detail();
                // SAFETY: Both pointers refer to live, aligned, writable objects.
                assert_eq!(unsafe { $export(s, b, &raw mut out, &raw mut detail) }, 0);
                assert_eq!(out.to_bits(), expected.to_bits());
                assert_eq!(detail, RmPhysstatsErrorDetail::zero());
                for (s, b, code, field, reason) in [
                    (-1.0, 1.0, 257, c"s", c"must be at least 0"),
                    (1.0, 0.0, 513, c"b", c"must be above 0"),
                    (<$ty>::NAN, 1.0, 257, c"s", c"must be finite"),
                    (
                        <$ty>::MAX,
                        <$ty>::MIN_POSITIVE,
                        2,
                        c"",
                        c"s / b is not finite",
                    ),
                ] {
                    out = -17.0;
                    // SAFETY: Both pointers refer to live, aligned, writable objects.
                    assert_eq!(
                        unsafe { $export(s, b, &raw mut out, &raw mut detail) },
                        code
                    );
                    assert_eq!(out.to_bits(), {
                        let sentinel: $ty = -17.0;
                        sentinel.to_bits()
                    });
                    assert_eq!(detail.code, code);
                    assert_eq!(detail.set, 0);
                    // SAFETY: The detail arrays contain zero-terminated text.
                    assert_eq!(unsafe { CStr::from_ptr(detail.field.as_ptr()) }, field);
                    // SAFETY: The detail arrays contain zero-terminated text.
                    assert_eq!(unsafe { CStr::from_ptr(detail.reason.as_ptr()) }, reason);
                    // SAFETY: The output is valid; a null detail is allowed.
                    assert_eq!(
                        unsafe { $export(s, b, &raw mut out, core::ptr::null_mut()) },
                        code
                    );
                    assert_eq!(out.to_bits(), {
                        let sentinel: $ty = -17.0;
                        sentinel.to_bits()
                    });
                }
                // SAFETY: Null output is checked before use; detail is valid.
                assert_eq!(
                    unsafe { $export(-1.0, 0.0, core::ptr::null_mut(), &raw mut detail) },
                    771
                );
                assert_eq!(detail.code, 771);
                // SAFETY: The detail arrays contain zero-terminated text.
                assert_eq!(unsafe { CStr::from_ptr(detail.field.as_ptr()) }, c"out");
                // SAFETY: The detail arrays contain zero-terminated text.
                assert_eq!(
                    unsafe { CStr::from_ptr(detail.reason.as_ptr()) },
                    c"the pointer is null"
                );
                // SAFETY: Null output is checked; a null detail is allowed.
                assert_eq!(
                    unsafe { $export(1.0, 1.0, core::ptr::null_mut(), core::ptr::null_mut()) },
                    771
                );
            }
        };
    }
    boundary_test!(
        boundary_f64,
        f64,
        rm_physstats_asimov_discovery_z,
        "../../tests/fixtures/cases.tsv"
    );
    boundary_test!(
        boundary_f32,
        f32,
        rm_physstats_asimov_discovery_z_f32,
        "../../tests/fixtures/cases_f32.tsv"
    );

    #[test]
    fn detail_layout() {
        assert_eq!(core::mem::size_of::<RmPhysstatsErrorDetail>(), 208);
        macro_rules! offset {
            ($($field:ident: $offset:literal),*) => { $(assert_eq!(core::mem::offset_of!(RmPhysstatsErrorDetail, $field), $offset);)* };
        }
        offset!(code: 0, set: 4, expected: 8, found: 16, index: 24, expected_value: 32, found_value: 40, field: 48, reason: 80);
    }
}
