//! Stateless C bindings for physics counting statistics.
#![cfg_attr(not(feature = "std"), no_std)]
mod number_forms;
mod number_forms_generated;
pub use number_forms::RmRatio;
use number_forms::input;
pub use number_forms_generated::*;
pub mod multi_u;
pub mod scalar_u;
pub mod uncertain;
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
    let (kind, field, reason) = match e {
        Error::InvalidInput { name, reason } => (RM_PHYSSTATS_INVALID_INPUT, *name, *reason),
        Error::NoValue { reason } => (RM_PHYSSTATS_NO_VALUE, "", *reason),
        _ => (RM_PHYSSTATS_UNKNOWN_ERROR, "", "unknown error"),
    };
    let position = params
        .iter()
        .zip(1_i32..)
        .find(|(names, _)| kind == RM_PHYSSTATS_INVALID_INPUT && names.contains(&field))
        .map_or(0, |(_, p)| p);
    let code = kind + 256 * position;
    Fault {
        code,
        field,
        reason,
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
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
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
    unsafe { out.write(value) };
    Ok(())
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmPhysstatsErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| RmPhysstatsErrorDetail::zero());
    let code = value.code;
    if !detail.is_null() {
        // SAFETY: The export's caller guarantees writable, aligned detail storage when non-null.
        unsafe { detail.write(value) };
    }
    code
}
/// C argument mappings: `f64` is `double`; generic `T` also has an `_f32`
/// twin using `float`. Integers retain their widths: `u64`/`uint64_t`,
/// `i64`/`int64_t`, `usize`/`size_t`, and `u32`/`uint32_t`.
/// Booleans use `int32_t` (0 or 1). Slices use a pointer and `size_t` length;
/// an empty slice still requires a non-null pointer. Fixed arrays use a pointer
/// to the whole array; `[T; 2]` outputs are `double (*out)[2]` or `float (*out)[2]`,
/// ordered `[p, z]`. Result structs use `#[repr(C)]` mirrors with `From` conversions.
/// Optional results use a value and `int32_t` flag. Vectors use a caller buffer,
/// capacity and written count. Callbacks use a C function pointer and `void *ctx`.
/// Enums without data use `int32_t` codes. Outputs precede the optional `detail`.
macro_rules! abi {
    (real, $t:ty) => { $t };
    (output, $t:ty) => { *mut $t };
    (count, $t:ty) => { u32 };
    (pair_output, $t:ty) => { *mut [$t; 2] };
    (triple_output, $t:ty) => { *mut [$t; 3] };
    (quint_output, $t:ty) => { *mut [$t; 5] };
    (count_output, $t:ty) => { *mut u32 };
    (count_pair_output, $t:ty) => { *mut [u32; 2] };
}
macro_rules! null {
    ($p:ident, real) => {
        false
    };
    ($p:ident, count) => {
        false
    };
    ($p:ident, pair_output) => {
        $p.is_null()
    };
    ($p:ident, output) => {
        $p.is_null()
    };
    ($p:ident, triple_output) => {
        $p.is_null()
    };
    ($p:ident, quint_output) => {
        $p.is_null()
    };
    ($p:ident, count_output) => {
        $p.is_null()
    };
    ($p:ident, count_pair_output) => {
        $p.is_null()
    };
}
macro_rules! names {
    ($p:ident, $kind:ident) => {
        core::slice::from_ref(&stringify!($p))
    };
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, ($($p:ident: $kind:ident),*), $body:block) => {
        #[doc = $doc]
        /// # Safety
        /// Pointers must be aligned, writable and non-overlapping. Only `detail` may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f64($($p: abi!($kind, f64),)* detail: *mut RmPhysstatsErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], &[$(names!($p, $kind)),*], || $body);
            // SAFETY: Required pointers were checked; the caller guarantees valid output storage.
            let result = unsafe { put(result) };
            // SAFETY: The caller guarantees valid detail storage or a null pointer.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        /// # Safety
        /// Pointers must be aligned, writable and non-overlapping. Only `detail` may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32($($p: abi!($kind, f32),)* detail: *mut RmPhysstatsErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], &[$(names!($p, $kind)),*], || $body);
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
        RM_PHYSSTATS_ABSENT_LIMIT => c"absent_limit".as_ptr(),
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
export!("Median discovery significance with background uncertainty.", rm_physstats_asimov_discovery_z_unc, rm_physstats_asimov_discovery_z_unc_f32, (s: real, b: real, sigma_b: real, out: output), {
    ricemath_phys_stats::asimov_discovery_z_unc(s, b, sigma_b).map(|value| (out, value))
});
export!("Median exclusion significance.", rm_physstats_asimov_exclusion_z, rm_physstats_asimov_exclusion_z_f32, (s: real, b: real, out: output), {
    ricemath_phys_stats::asimov_exclusion_z(s, b).map(|value| (out, value))
});
export!("Standard normal upper tail.", rm_physstats_normal_sf, rm_physstats_normal_sf_f32, (z: real, out: output), {
    ricemath_phys_stats::normal_sf(z).map(|value| (out, value))
});
export!("Standard normal distribution function.", rm_physstats_normal_cdf, rm_physstats_normal_cdf_f32, (z: real, out: output), {
    ricemath_phys_stats::normal_cdf(z).map(|value| (out, value))
});
export!("One-sided Gaussian significance of a p-value.", rm_physstats_z_from_p, rm_physstats_z_from_p_f32, (p: real, out: output), {
    ricemath_phys_stats::z_from_p(p).map(|value| (out, value))
});
export!("Half-chi-square p-value and significance; out points to [p, z].", rm_physstats_p_value_from_q, rm_physstats_p_value_from_q_f32, (q: real, out: pair_output), {
    ricemath_phys_stats::p_value_from_q(q).map(|value| (out, value))
});
export!("Boundary-adjusted p-value and significance; out points to [p, z].", rm_physstats_p_value_q_tilde, rm_physstats_p_value_q_tilde_f32, (q: real, mu_over_sigma: real, out: pair_output), {
    ricemath_phys_stats::p_value_q_tilde(q, mu_over_sigma).map(|value| (out, value))
});
export!("Asymptotic CLs ratio.", rm_physstats_cls_from_q, rm_physstats_cls_from_q_f32, (q: real, q_asimov: real, out: output), {
    ricemath_phys_stats::cls_from_q(q, q_asimov).map(|value| (out, value))
});
export!("Expected asymptotic CLs upper limit.", rm_physstats_expected_cls_limit, rm_physstats_expected_cls_limit_f32, (sigma: real, cl: real, n_sigma: real, out: output), {
    ricemath_phys_stats::expected_cls_limit(sigma, cl, n_sigma).map(|value| (out, value))
});
export!("Gross-Vitells global p-value bound.", rm_physstats_gross_vitells_p_global, rm_physstats_gross_vitells_p_global_f32, (q: real, n_ref: real, q_ref: real, out: output), {
    ricemath_phys_stats::gross_vitells_p_global(q, n_ref, q_ref).map(|value| (out, value))
});
export!("Gross-Vitells trials factor.", rm_physstats_trials_factor, rm_physstats_trials_factor_f32, (q: real, n_ref: real, q_ref: real, out: output), {
    ricemath_phys_stats::trials_factor(q, n_ref, q_ref).map(|value| (out, value))
});
export!("Sidak global p-value.", rm_physstats_sidak_p_global, rm_physstats_sidak_p_global_f32, (p_local: real, trials: real, out: output), {
    ricemath_phys_stats::sidak_p_global(p_local, trials).map(|value| (out, value))
});
export!("Signed Li-Ma on/off significance.", rm_physstats_li_ma_z, rm_physstats_li_ma_z_f32, (n_on: count, n_off: count, alpha: real, out: output), {
    ricemath_phys_stats::li_ma_z(n_on, n_off, alpha).map(|value| (out, value))
});
export!("Profiled background of the on/off model.", rm_physstats_onoff_profile_b, rm_physstats_onoff_profile_b_f32, (n_on: count, n_off: count, tau: real, s: real, out: output), {
    ricemath_phys_stats::onoff_profile_b(n_on, n_off, tau, s).map(|value| (out, value))
});
export!("On/off profile likelihood-ratio statistic.", rm_physstats_onoff_q, rm_physstats_onoff_q_f32, (n_on: count, n_off: count, tau: real, s: real, out: output), {
    ricemath_phys_stats::onoff_q(n_on, n_off, tau, s).map(|value| (out, value))
});
export!("Poisson probability mass.", rm_physstats_poisson_pmf, rm_physstats_poisson_pmf_f32, (n: count, mu: real, out: output), {
    ricemath_phys_stats::poisson_pmf(n,mu).map(|value| (out, value))
});
export!("Poisson distribution function.", rm_physstats_poisson_cdf, rm_physstats_poisson_cdf_f32, (n: count, mu: real, out: output), {
    ricemath_phys_stats::poisson_cdf(n,mu).map(|value| (out, value))
});
export!("Poisson upper tail above n.", rm_physstats_poisson_sf, rm_physstats_poisson_sf_f32, (n: count, mu: real, out: output), {
    ricemath_phys_stats::poisson_sf(n,mu).map(|value| (out, value))
});
export!("CLs values; out points to three values.", rm_physstats_cls_values, rm_physstats_cls_values_f32, (n: count, s: real, b: real, out: triple_output), {
    ricemath_phys_stats::cls_values(n,s,b).map(|value| (out, value))
});
export!("CLs upper limit on the signal.", rm_physstats_cls_upper_limit, rm_physstats_cls_upper_limit_f32, (n: count, b: real, cl: real, out: output), {
    ricemath_phys_stats::cls_upper_limit(n,b,cl).map(|value| (out, value))
});
export!("Expected CLs limits; out points to five values.", rm_physstats_cls_expected_limits, rm_physstats_cls_expected_limits_f32, (b: real, cl: real, out: quint_output), {
    ricemath_phys_stats::cls_expected_limits(b,cl).map(|value| (out, value))
});
export!("Counting discovery p-value and significance; out points to [p, z].", rm_physstats_discovery_p_value, rm_physstats_discovery_p_value_f32, (n: count, b: real, out: pair_output), {
    ricemath_phys_stats::discovery_p_value(n,b).map(|value| (out, value))
});
export!("Likelihood-ratio discovery significance.", rm_physstats_lr_discovery_z, rm_physstats_lr_discovery_z_f32, (n: count, b: real, out: output), {
    ricemath_phys_stats::lr_discovery_z(n,b).map(|value| (out, value))
});
export!("Smallest count that reaches the significance; out is a u32.", rm_physstats_discovery_count, rm_physstats_discovery_count_f32, (b: real, z: real, out: count_output), {
    ricemath_phys_stats::discovery_count(b,z).map(|value| (out, value))
});
export!("Feldman-Cousins acceptance region; out points to two counts.", rm_physstats_fc_acceptance, rm_physstats_fc_acceptance_f32, (mu: real, b: real, cl: real, out: count_pair_output), {
    ricemath_phys_stats::fc_acceptance(mu,b,cl).map(|value| (out, value))
});
export!("Feldman-Cousins interval; out points to two values.", rm_physstats_fc_interval, rm_physstats_fc_interval_f32, (n: count, b: real, cl: real, step: real, mu_max: real, out: pair_output), {
    ricemath_phys_stats::fc_interval(n,b,cl,step,mu_max).map(|value| (out, value))
});
export!("Classical Poisson upper limit.", rm_physstats_upper_limit, rm_physstats_upper_limit_f32, (n: count, cl: real, out: output), {
    ricemath_phys_stats::upper_limit(n,cl).map(|value| (out, value))
});
export!("Classical Poisson lower limit.", rm_physstats_lower_limit, rm_physstats_lower_limit_f32, (n: count, cl: real, out: output), {
    ricemath_phys_stats::lower_limit(n,cl).map(|value| (out, value))
});
export!("Central Poisson interval; out points to two values.", rm_physstats_central_interval, rm_physstats_central_interval_f32, (n: count, cl: real, out: pair_output), {
    ricemath_phys_stats::central_interval(n,cl).map(|value| (out, value))
});
export!("Regularized incomplete beta function.", rm_physstats_beta_cdf, rm_physstats_beta_cdf_f32, (x: real, a: real, b: real, out: output), {
    ricemath_phys_stats::beta_cdf(x, a, b).map(|value| (out, value))
});
export!("Beta quantile.", rm_physstats_beta_quantile, rm_physstats_beta_quantile_f32, (p: real, a: real, b: real, out: output), {
    ricemath_phys_stats::beta_quantile(p, a, b).map(|value| (out, value))
});
export!("Bayesian credible interval of a fraction; out points to two values.", rm_physstats_fraction_interval_bayes, rm_physstats_fraction_interval_bayes_f32, (k: count, n: count, cl: real, prior_a: real, prior_b: real, out: pair_output), {
    ricemath_phys_stats::fraction_interval_bayes(k, n, cl, prior_a, prior_b).map(|value| (out, value))
});
export!("Median of the Bayesian posterior of a fraction.", rm_physstats_fraction_median_bayes, rm_physstats_fraction_median_bayes_f32, (k: count, n: count, prior_a: real, prior_b: real, out: output), {
    ricemath_phys_stats::fraction_median_bayes(k, n, prior_a, prior_b).map(|value| (out, value))
});
export!("Exact (Clopper-Pearson) interval of a fraction; out points to two values.", rm_physstats_fraction_interval_exact, rm_physstats_fraction_interval_exact_f32, (k: count, n: count, cl: real, out: pair_output), {
    ricemath_phys_stats::fraction_interval_exact(k, n, cl).map(|value| (out, value))
});
export!("Wilson score interval of a fraction; out points to two values.", rm_physstats_fraction_interval_wilson, rm_physstats_fraction_interval_wilson_f32, (k: count, n: count, cl: real, out: pair_output), {
    ricemath_phys_stats::fraction_interval_wilson(k, n, cl).map(|value| (out, value))
});
/// Run a slice export: null checks, then the body with the slices built from `len`.
macro_rules! slice_run {
    ($detail:ident, [$(($p:ident, $null:expr)),*], [$($names:expr),*], $body:expr) => {{
        let result = run(&[$(($null, stringify!($p))),*], &[$($names),*], || $body);
        // SAFETY: Required pointers were checked; the caller guarantees valid output storage.
        let result = unsafe { put(result) };
        // SAFETY: The caller guarantees valid detail storage or a null pointer.
        unsafe { finish(result, $detail) }
    }};
}
/// Cash statistic. `counts` and `model` each hold `len` values.
/// # Safety
/// Pointers must be aligned, readable (`counts`, `model`) or writable (`out`). Only `detail` may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_cash(
    counts: *const u32,
    model: *const f64,
    len: usize,
    out: *mut f64,
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The pointers are checked for null and the caller guarantees `len` values.
    slice_run!(
        detail,
        [
            (counts, counts.is_null()),
            (model, model.is_null()),
            (len, false),
            (out, out.is_null())
        ],
        [&["counts"], &["model"], &["len"], &["out"]],
        {
            // SAFETY: `counts` was checked for null; the caller guarantees `len` values.
            let s0 = unsafe { core::slice::from_raw_parts(counts, len) };
            // SAFETY: `model` was checked for null; the caller guarantees `len` values.
            let s1 = unsafe { core::slice::from_raw_parts(model, len) };
            ricemath_phys_stats::cash(s0, s1).map(|value| (out, value))
        }
    )
}
/// Cash statistic, single precision.
/// # Safety
/// As `rm_physstats_cash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_cash_f32(
    counts: *const u32,
    model: *const f32,
    len: usize,
    out: *mut f32,
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The pointers are checked for null and the caller guarantees `len` values.
    slice_run!(
        detail,
        [
            (counts, counts.is_null()),
            (model, model.is_null()),
            (len, false),
            (out, out.is_null())
        ],
        [&["counts"], &["model"], &["len"], &["out"]],
        {
            // SAFETY: `counts` was checked for null; the caller guarantees `len` values.
            let s0 = unsafe { core::slice::from_raw_parts(counts, len) };
            // SAFETY: `model` was checked for null; the caller guarantees `len` values.
            let s1 = unsafe { core::slice::from_raw_parts(model, len) };
            ricemath_phys_stats::cash(s0, s1).map(|value| (out, value))
        }
    )
}
/// C statistic (Cash minus the saturated term). `counts` and `model` each hold `len` values.
/// # Safety
/// As `rm_physstats_cash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_cstat(
    counts: *const u32,
    model: *const f64,
    len: usize,
    out: *mut f64,
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The pointers are checked for null and the caller guarantees `len` values.
    slice_run!(
        detail,
        [
            (counts, counts.is_null()),
            (model, model.is_null()),
            (len, false),
            (out, out.is_null())
        ],
        [&["counts"], &["model"], &["len"], &["out"]],
        {
            // SAFETY: `counts` was checked for null; the caller guarantees `len` values.
            let s0 = unsafe { core::slice::from_raw_parts(counts, len) };
            // SAFETY: `model` was checked for null; the caller guarantees `len` values.
            let s1 = unsafe { core::slice::from_raw_parts(model, len) };
            ricemath_phys_stats::cstat(s0, s1).map(|value| (out, value))
        }
    )
}
/// C statistic, single precision.
/// # Safety
/// As `rm_physstats_cash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_cstat_f32(
    counts: *const u32,
    model: *const f32,
    len: usize,
    out: *mut f32,
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The pointers are checked for null and the caller guarantees `len` values.
    slice_run!(
        detail,
        [
            (counts, counts.is_null()),
            (model, model.is_null()),
            (len, false),
            (out, out.is_null())
        ],
        [&["counts"], &["model"], &["len"], &["out"]],
        {
            // SAFETY: `counts` was checked for null; the caller guarantees `len` values.
            let s0 = unsafe { core::slice::from_raw_parts(counts, len) };
            // SAFETY: `model` was checked for null; the caller guarantees `len` values.
            let s1 = unsafe { core::slice::from_raw_parts(model, len) };
            ricemath_phys_stats::cstat(s0, s1).map(|value| (out, value))
        }
    )
}
/// Expected value and standard deviation of the C statistic; `out` points to two values.
/// # Safety
/// As `rm_physstats_cash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_cstat_expected(
    model: *const f64,
    len: usize,
    out: *mut [f64; 2],
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The pointers are checked for null and the caller guarantees `len` values.
    slice_run!(
        detail,
        [(model, model.is_null()), (len, false), (out, out.is_null())],
        [&["model"], &["len"], &["out"]],
        {
            // SAFETY: `model` was checked for null; the caller guarantees `len` values.
            let s0 = unsafe { core::slice::from_raw_parts(model, len) };
            ricemath_phys_stats::cstat_expected(s0).map(|value| (out, value))
        }
    )
}
/// Expected value and standard deviation of the C statistic, single precision.
/// # Safety
/// As `rm_physstats_cash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_cstat_expected_f32(
    model: *const f32,
    len: usize,
    out: *mut [f32; 2],
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The pointers are checked for null and the caller guarantees `len` values.
    slice_run!(
        detail,
        [(model, model.is_null()), (len, false), (out, out.is_null())],
        [&["model"], &["len"], &["out"]],
        {
            // SAFETY: `model` was checked for null; the caller guarantees `len` values.
            let s0 = unsafe { core::slice::from_raw_parts(model, len) };
            ricemath_phys_stats::cstat_expected(s0).map(|value| (out, value))
        }
    )
}
/// W statistic of on/off counts with a known ratio `tau`. The three arrays hold `len` values.
/// # Safety
/// As `rm_physstats_cash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_wstat(
    on_counts: *const u32,
    off_counts: *const u32,
    model_signal: *const f64,
    len: usize,
    tau: f64,
    out: *mut f64,
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The pointers are checked for null and the caller guarantees `len` values.
    slice_run!(
        detail,
        [
            (on_counts, on_counts.is_null()),
            (off_counts, off_counts.is_null()),
            (model_signal, model_signal.is_null()),
            (len, false),
            (tau, false),
            (out, out.is_null())
        ],
        [
            &["on_counts"],
            &["off_counts"],
            &["model_signal"],
            &["len"],
            &["tau"],
            &["out"]
        ],
        {
            // SAFETY: `on_counts` was checked for null; the caller guarantees `len` values.
            let s0 = unsafe { core::slice::from_raw_parts(on_counts, len) };
            // SAFETY: `off_counts` was checked for null; the caller guarantees `len` values.
            let s1 = unsafe { core::slice::from_raw_parts(off_counts, len) };
            // SAFETY: `model_signal` was checked for null; the caller guarantees `len` values.
            let s2 = unsafe { core::slice::from_raw_parts(model_signal, len) };
            ricemath_phys_stats::wstat(s0, s1, tau, s2).map(|value| (out, value))
        }
    )
}
/// W statistic, single precision.
/// # Safety
/// As `rm_physstats_cash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_wstat_f32(
    on_counts: *const u32,
    off_counts: *const u32,
    model_signal: *const f32,
    len: usize,
    tau: f32,
    out: *mut f32,
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The pointers are checked for null and the caller guarantees `len` values.
    slice_run!(
        detail,
        [
            (on_counts, on_counts.is_null()),
            (off_counts, off_counts.is_null()),
            (model_signal, model_signal.is_null()),
            (len, false),
            (tau, false),
            (out, out.is_null())
        ],
        [
            &["on_counts"],
            &["off_counts"],
            &["model_signal"],
            &["len"],
            &["tau"],
            &["out"]
        ],
        {
            // SAFETY: `on_counts` was checked for null; the caller guarantees `len` values.
            let s0 = unsafe { core::slice::from_raw_parts(on_counts, len) };
            // SAFETY: `off_counts` was checked for null; the caller guarantees `len` values.
            let s1 = unsafe { core::slice::from_raw_parts(off_counts, len) };
            // SAFETY: `model_signal` was checked for null; the caller guarantees `len` values.
            let s2 = unsafe { core::slice::from_raw_parts(model_signal, len) };
            ricemath_phys_stats::wstat(s0, s1, tau, s2).map(|value| (out, value))
        }
    )
}
/// On/off binomial and Gaussian Feldman-Cousins exports. They sit in a module because the WASM
/// name list in `wasm/` does not hold them yet, and its test counts top-level `export!` lines.
pub mod onoff_fc {
    use super::{RmPhysstatsErrorDetail, finish, put, run};
    export!("Binomial on/off p-value.", rm_physstats_onoff_p_bi, rm_physstats_onoff_p_bi_f32, (n_on: count, n_off: count, tau: real, out: output), {
        ricemath_phys_stats::onoff_p_bi(n_on, n_off, tau).map(|value| (out, value))
    });
    export!("Binomial on/off significance.", rm_physstats_onoff_z_bi, rm_physstats_onoff_z_bi_f32, (n_on: count, n_off: count, tau: real, out: output), {
        ricemath_phys_stats::onoff_z_bi(n_on, n_off, tau).map(|value| (out, value))
    });
    export!("Gaussian Feldman-Cousins acceptance range; out points to two values.", rm_physstats_fc_gauss_acceptance, rm_physstats_fc_gauss_acceptance_f32, (m: real, cl: real, out: pair_output), {
        ricemath_phys_stats::fc_gauss_acceptance(m, cl).map(|value| (out, value))
    });
    export!("Gaussian Feldman-Cousins interval; out points to two values.", rm_physstats_fc_gauss_interval, rm_physstats_fc_gauss_interval_f32, (x: real, cl: real, out: pair_output), {
        ricemath_phys_stats::fc_gauss_interval(x, cl).map(|value| (out, value))
    });
    export!("Gaussian Feldman-Cousins interval with a standard deviation; out points to two values.", rm_physstats_fc_gauss_interval_sigma, rm_physstats_fc_gauss_interval_sigma_f32, (x: real, sigma: real, cl: real, out: pair_output), {
        ricemath_phys_stats::fc_gauss_interval_sigma(x, sigma, cl).map(|value| (out, value))
    });
}
pub use onoff_fc::*;
/// The upper limit of a ratio does not exist; the limit output is NaN.
pub const RM_PHYSSTATS_ABSENT_LIMIT: i32 = 6;
fn ratio_method<T: ricemath_phys_stats::Float>(
    method: u32,
    prior_a: T,
    prior_b: T,
) -> Result<ricemath_phys_stats::RatioMethod<T>, Error> {
    match method {
        0 => Ok(ricemath_phys_stats::RatioMethod::Exact),
        1 => Ok(ricemath_phys_stats::RatioMethod::Wilson),
        2 => Ok(ricemath_phys_stats::RatioMethod::Bayes { prior_a, prior_b }),
        _ => Err(Error::InvalidInput {
            name: "method",
            reason: "method must be 0 (exact), 1 (wilson) or 2 (bayes)",
        }),
    }
}
macro_rules! count_ratio_export {
    ($name:ident, $t:ty) => {
        unsafe extern "C" fn $name(
            a: u32,
            b: u32,
            exposure_a: $t,
            exposure_b: $t,
            cl: $t,
            method: u32,
            prior_a: $t,
            prior_b: $t,
            out: *mut [$t; 2],
            detail: *mut RmPhysstatsErrorDetail,
        ) -> i32 {
            let params: &[&[&str]] = &[
                &["a"],
                &["b"],
                &["exposure_a"],
                &["exposure_b"],
                &["cl"],
                &["method"],
                &["prior_a"],
                &["prior_b"],
            ];
            let result = run(
                &[
                    (false, "a"),
                    (false, "b"),
                    (false, "exposure_a"),
                    (false, "exposure_b"),
                    (false, "cl"),
                    (false, "method"),
                    (false, "prior_a"),
                    (false, "prior_b"),
                    (out.is_null(), "out"),
                ],
                params,
                || {
                    let m = ratio_method(method, prior_a, prior_b)?;
                    ricemath_phys_stats::count_ratio_interval(a, b, exposure_a, exposure_b, cl, m)
                },
            );
            let mut absent = false;
            let result = result.map(|(low, high)| {
                absent = high.is_none();
                (out, [low, high.unwrap_or(<$t>::NAN)])
            });
            // SAFETY: Required pointers were checked; the caller guarantees valid output storage.
            let result = unsafe { put(result) };
            let result = result.and_then(|()| {
                if absent {
                    Err(Fault {
                        code: RM_PHYSSTATS_ABSENT_LIMIT,
                        field: "b",
                        reason: "the upper limit does not exist",
                    })
                } else {
                    Ok(())
                }
            });
            // SAFETY: The caller guarantees valid detail storage or a null pointer.
            unsafe { finish(result, detail) }
        }
    };
}
count_ratio_export!(rm_physstats_count_ratio_interval_impl, f64);
count_ratio_export!(rm_physstats_count_ratio_interval_f32_impl, f32);
/// Limits of the ratio of two counts; out is [low, high]. high is NaN and the status is `RM_PHYSSTATS_ABSENT_LIMIT` when the upper limit does not exist. method: 0 exact, 1 wilson, 2 bayes (priors).
/// # Safety
/// Pointers must be aligned, writable and non-overlapping. Only `detail` may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_count_ratio_interval(
    a: u32,
    b: u32,
    exposure_a: f64,
    exposure_b: f64,
    cl: f64,
    method: u32,
    prior_a: f64,
    prior_b: f64,
    out: *mut [f64; 2],
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The caller upholds the pointer rules of this export.
    unsafe {
        rm_physstats_count_ratio_interval_impl(
            a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b, out, detail,
        )
    }
}
/// Limits of the ratio of two counts; out is [low, high]. high is NaN and the status is `RM_PHYSSTATS_ABSENT_LIMIT` when the upper limit does not exist. method: 0 exact, 1 wilson, 2 bayes (priors).
/// # Safety
/// Pointers must be aligned, writable and non-overlapping. Only `detail` may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_count_ratio_interval_f32(
    a: u32,
    b: u32,
    exposure_a: f32,
    exposure_b: f32,
    cl: f32,
    method: u32,
    prior_a: f32,
    prior_b: f32,
    out: *mut [f32; 2],
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The caller upholds the pointer rules of this export.
    unsafe {
        rm_physstats_count_ratio_interval_f32_impl(
            a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b, out, detail,
        )
    }
}
macro_rules! hardness_export {
    ($name:ident, $t:ty) => {
        unsafe extern "C" fn $name(
            hard: u32,
            soft: u32,
            exposure_hard: $t,
            exposure_soft: $t,
            cl: $t,
            method: u32,
            prior_a: $t,
            prior_b: $t,
            out: *mut [$t; 2],
            detail: *mut RmPhysstatsErrorDetail,
        ) -> i32 {
            let params: &[&[&str]] = &[
                &["hard"],
                &["soft"],
                &["exposure_hard"],
                &["exposure_soft"],
                &["cl"],
                &["method"],
                &["prior_a"],
                &["prior_b"],
            ];
            let result = run(
                &[
                    (false, "hard"),
                    (false, "soft"),
                    (false, "exposure_hard"),
                    (false, "exposure_soft"),
                    (false, "cl"),
                    (false, "method"),
                    (false, "prior_a"),
                    (false, "prior_b"),
                    (out.is_null(), "out"),
                ],
                params,
                || {
                    let m = ratio_method(method, prior_a, prior_b)?;
                    ricemath_phys_stats::hardness_ratio_interval(
                        hard,
                        soft,
                        exposure_hard,
                        exposure_soft,
                        cl,
                        m,
                    )
                    .map(|value| (out, value))
                },
            );
            // SAFETY: Required pointers were checked; the caller guarantees valid output storage.
            let result = unsafe { put(result) };
            // SAFETY: The caller guarantees valid detail storage or a null pointer.
            unsafe { finish(result, detail) }
        }
    };
}
hardness_export!(rm_physstats_hardness_ratio_interval_impl, f64);
hardness_export!(rm_physstats_hardness_ratio_interval_f32_impl, f32);
/// Limits of the hardness ratio; out is [low, high] inside [-1, 1]; the upper limit is 1 when the rate ratio has none, so no limit is absent. method: 0 exact, 1 wilson, 2 bayes (priors).
/// # Safety
/// Pointers must be aligned, writable and non-overlapping. Only `detail` may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_hardness_ratio_interval(
    hard: u32,
    soft: u32,
    exposure_hard: f64,
    exposure_soft: f64,
    cl: f64,
    method: u32,
    prior_a: f64,
    prior_b: f64,
    out: *mut [f64; 2],
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The caller upholds the pointer rules of this export.
    unsafe {
        rm_physstats_hardness_ratio_interval_impl(
            hard,
            soft,
            exposure_hard,
            exposure_soft,
            cl,
            method,
            prior_a,
            prior_b,
            out,
            detail,
        )
    }
}
/// Limits of the hardness ratio; out is [low, high] inside [-1, 1]; the upper limit is 1 when the rate ratio has none, so no limit is absent. method: 0 exact, 1 wilson, 2 bayes (priors).
/// # Safety
/// Pointers must be aligned, writable and non-overlapping. Only `detail` may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_physstats_hardness_ratio_interval_f32(
    hard: u32,
    soft: u32,
    exposure_hard: f32,
    exposure_soft: f32,
    cl: f32,
    method: u32,
    prior_a: f32,
    prior_b: f32,
    out: *mut [f32; 2],
    detail: *mut RmPhysstatsErrorDetail,
) -> i32 {
    // SAFETY: The caller upholds the pointer rules of this export.
    unsafe {
        rm_physstats_hardness_ratio_interval_f32_impl(
            hard,
            soft,
            exposure_hard,
            exposure_soft,
            cl,
            method,
            prior_a,
            prior_b,
            out,
            detail,
        )
    }
}
#[cfg(test)]
mod tests {
    use super::{
        rm_physstats_asimov_discovery_z as export_f64,
        rm_physstats_asimov_discovery_z_f32 as export_f32, *,
    };
    use core::ffi::CStr;
    fn check_text<const N: usize>(actual: [c_char; N], expected: &CStr) {
        let bytes = actual.map(|ch| u8::from_ne_bytes(ch.to_ne_bytes()));
        assert_eq!(CStr::from_bytes_until_nul(&bytes).unwrap(), expected);
        let padding = bytes.iter().skip(expected.to_bytes().len());
        assert!(padding.copied().all(|byte| byte == 0));
    }
    macro_rules! output_value {
        (real, $value:expr) => {
            $value
        };
        (pair, $value:expr) => {
            [$value; 2]
        };
        (count, $value:expr) => {{
            let _ = $value;
            7_u32
        }};
        (cpair, $value:expr) => {{
            let _ = $value;
            [7_u32; 2]
        }};
        (triple, $value:expr) => {
            [$value; 3]
        };
        (quint, $value:expr) => {
            [$value; 5]
        };
    }
    macro_rules! output_bits {
        (real, $value:expr) => {
            $value.to_bits()
        };
        (pair, $value:expr) => {
            $value.map(|value| value.to_bits())
        };
        (triple, $value:expr) => {
            $value.map(|value| value.to_bits())
        };
        (quint, $value:expr) => {
            $value.map(|value| value.to_bits())
        };
        (count, $value:expr) => {
            $value
        };
        (cpair, $value:expr) => {
            $value
        };
    }
    macro_rules! row_test {
        ($test:ident, $ty:ty, $suffix:literal, $core:ident, $export:ident,
         $shape:ident, ($($arg:ident: $arg_ty:ty),+),
         ($($bad:expr),+), $code:expr, $field:literal, $reason:literal) => {
            #[test]
            fn $test() {
                let invoke = |$($arg,)+ out, detail| {
                    // SAFETY: Tests pass live, separate storage or null pointers checked by the export.
                    unsafe { $export($($arg,)+ out, detail) }
                };
                let mut detail = fault_of(&Error::NoValue { reason: "old" }, &[]).detail();
                let sentinel: $ty = -17.0;
                let mut out = output_value!($shape, sentinel);
                let rows = include_str!(concat!("../../tests/fixtures/cases", $suffix, ".tsv"));
                let mut valid = 0;
                for row in rows.lines().filter(|line| {
                    let mut fields = line.split('\t');
                    fields.next() == Some(stringify!($core)) && fields.nth(3) == Some("-")
                }) {
                    let mut args = row.split('\t').nth(2).unwrap().split(',');
                    $(let $arg: $arg_ty = args.next().unwrap().trim().parse().unwrap();)+
                    let expected = ricemath_phys_stats::$core($($arg),+).unwrap();
                    assert_eq!(invoke($($arg,)+ &raw mut out, &raw mut detail), 0);
                    assert_eq!(output_bits!($shape, out), output_bits!($shape, expected));
                    assert_eq!(detail, RmPhysstatsErrorDetail::zero());
                    assert_eq!(invoke($($arg,)+ &raw mut out, core::ptr::null_mut()), 0);
                    assert_eq!(output_bits!($shape, out), output_bits!($shape, expected));
                    valid += 1;
                }
                assert!(valid > 0);
                out = output_value!($shape, sentinel);
                assert_eq!(invoke($($bad,)+ &raw mut out, &raw mut detail), $code);
                let mut expected = RmPhysstatsErrorDetail::zero();
                expected.code = $code;
                text(&mut expected.field, $field);
                text(&mut expected.reason, $reason);
                assert_eq!(detail, expected);
                assert_eq!(output_bits!($shape, out), output_bits!($shape, output_value!($shape, sentinel)));
                assert_eq!(invoke($($bad,)+ &raw mut out, core::ptr::null_mut()), $code);
                assert_eq!(output_bits!($shape, out), output_bits!($shape, output_value!($shape, sentinel)));
                let position = i32::try_from([$(stringify!($arg)),+].len() + 1).unwrap();
                let null_code = RM_PHYSSTATS_NULL_POINTER + 256 * position;
                assert_eq!(invoke($($bad,)+ core::ptr::null_mut(), &raw mut detail), null_code);
                expected.code = null_code;
                expected.field = [0; 32];
                text(&mut expected.field, "out");
                // Reset the text arrays before writing a shorter explanation.
                expected.reason = [0; 128];
                text(&mut expected.reason, "the pointer is null");
                assert_eq!(detail, expected);
                assert_eq!(invoke($($bad,)+ core::ptr::null_mut(), core::ptr::null_mut()), null_code);
            }
        };
    }
    row_test!(asimov_discovery_z_unc_f64, f64, "", asimov_discovery_z_unc, rm_physstats_asimov_discovery_z_unc, real, (s: f64, b: f64, sigma_b: f64), (1.0,1.0,-1.0), 769, "sigma_b", "must be at least 0");
    row_test!(asimov_exclusion_z_f64, f64, "", asimov_exclusion_z, rm_physstats_asimov_exclusion_z, real, (s: f64, b: f64), (1.0,0.0), 513, "b", "must be above 0");
    row_test!(normal_sf_f64, f64, "", normal_sf, rm_physstats_normal_sf, real, (z: f64), (<f64>::NAN), 257, "z", "must not be NaN");
    row_test!(normal_cdf_f64, f64, "", normal_cdf, rm_physstats_normal_cdf, real, (z: f64), (<f64>::NAN), 257, "z", "must not be NaN");
    row_test!(z_from_p_f64, f64, "", z_from_p, rm_physstats_z_from_p, real, (p: f64), (0.0), 257, "p", "must be above 0");
    row_test!(p_value_from_q_f64, f64, "", p_value_from_q, rm_physstats_p_value_from_q, pair, (q: f64), (-1.0), 257, "q", "must be at least 0");
    row_test!(p_value_q_tilde_f64, f64, "", p_value_q_tilde, rm_physstats_p_value_q_tilde, pair, (q: f64, mu_over_sigma: f64), (1.0,0.0), 513, "mu_over_sigma", "must be above 0");
    row_test!(cls_from_q_f64, f64, "", cls_from_q, rm_physstats_cls_from_q, real, (q: f64, q_asimov: f64), (1.0,-1.0), 513, "q_asimov", "must be at least 0");
    row_test!(expected_cls_limit_f64, f64, "", expected_cls_limit, rm_physstats_expected_cls_limit, real, (sigma: f64, cl: f64, n_sigma: f64), (0.0,0.95,0.0), 257, "sigma", "must be above 0");
    row_test!(gross_vitells_p_global_f64, f64, "", gross_vitells_p_global, rm_physstats_gross_vitells_p_global, real, (q: f64, n_ref: f64, q_ref: f64), (1.0,-1.0,1.0), 513, "n_ref", "must be at least 0");
    row_test!(trials_factor_f64, f64, "", trials_factor, rm_physstats_trials_factor, real, (q: f64, n_ref: f64, q_ref: f64), (1.0,1.0,-1.0), 769, "q_ref", "must be at least 0");
    row_test!(sidak_p_global_f64, f64, "", sidak_p_global, rm_physstats_sidak_p_global, real, (p_local: f64, trials: f64), (-1.0,1.0), 257, "p_local", "must be finite and in [0, 1]");
    row_test!(li_ma_z_f64, f64, "", li_ma_z, rm_physstats_li_ma_z, real, (n_on: u32, n_off: u32, alpha: f64), (1_000_001,1,1.0), 257, "n_on", "must be at most 1e6");
    row_test!(onoff_profile_b_f64, f64, "", onoff_profile_b, rm_physstats_onoff_profile_b, real, (n_on: u32, n_off: u32, tau: f64, s: f64), (1,1_000_001,1.0,1.0), 513, "n_off", "must be at most 1e6");
    row_test!(onoff_q_f64, f64, "", onoff_q, rm_physstats_onoff_q, real, (n_on: u32, n_off: u32, tau: f64, s: f64), (1,1,0.0,1.0), 769, "tau", "must be above 0");
    row_test!(asimov_discovery_z_unc_f32, f32, "_f32", asimov_discovery_z_unc, rm_physstats_asimov_discovery_z_unc_f32, real, (s: f32, b: f32, sigma_b: f32), (1.0,1.0,-1.0), 769, "sigma_b", "must be at least 0");
    row_test!(asimov_exclusion_z_f32, f32, "_f32", asimov_exclusion_z, rm_physstats_asimov_exclusion_z_f32, real, (s: f32, b: f32), (1.0,0.0), 513, "b", "must be above 0");
    row_test!(normal_sf_f32, f32, "_f32", normal_sf, rm_physstats_normal_sf_f32, real, (z: f32), (<f32>::NAN), 257, "z", "must not be NaN");
    row_test!(normal_cdf_f32, f32, "_f32", normal_cdf, rm_physstats_normal_cdf_f32, real, (z: f32), (<f32>::NAN), 257, "z", "must not be NaN");
    row_test!(z_from_p_f32, f32, "_f32", z_from_p, rm_physstats_z_from_p_f32, real, (p: f32), (0.0), 257, "p", "must be above 0");
    row_test!(p_value_from_q_f32, f32, "_f32", p_value_from_q, rm_physstats_p_value_from_q_f32, pair, (q: f32), (-1.0), 257, "q", "must be at least 0");
    row_test!(p_value_q_tilde_f32, f32, "_f32", p_value_q_tilde, rm_physstats_p_value_q_tilde_f32, pair, (q: f32, mu_over_sigma: f32), (1.0,0.0), 513, "mu_over_sigma", "must be above 0");
    row_test!(cls_from_q_f32, f32, "_f32", cls_from_q, rm_physstats_cls_from_q_f32, real, (q: f32, q_asimov: f32), (1.0,-1.0), 513, "q_asimov", "must be at least 0");
    row_test!(expected_cls_limit_f32, f32, "_f32", expected_cls_limit, rm_physstats_expected_cls_limit_f32, real, (sigma: f32, cl: f32, n_sigma: f32), (0.0,0.95,0.0), 257, "sigma", "must be above 0");
    row_test!(gross_vitells_p_global_f32, f32, "_f32", gross_vitells_p_global, rm_physstats_gross_vitells_p_global_f32, real, (q: f32, n_ref: f32, q_ref: f32), (1.0,-1.0,1.0), 513, "n_ref", "must be at least 0");
    row_test!(trials_factor_f32, f32, "_f32", trials_factor, rm_physstats_trials_factor_f32, real, (q: f32, n_ref: f32, q_ref: f32), (1.0,1.0,-1.0), 769, "q_ref", "must be at least 0");
    row_test!(sidak_p_global_f32, f32, "_f32", sidak_p_global, rm_physstats_sidak_p_global_f32, real, (p_local: f32, trials: f32), (-1.0,1.0), 257, "p_local", "must be finite and in [0, 1]");
    row_test!(li_ma_z_f32, f32, "_f32", li_ma_z, rm_physstats_li_ma_z_f32, real, (n_on: u32, n_off: u32, alpha: f32), (1_000_001,1,1.0), 257, "n_on", "must be at most 1e6");
    row_test!(onoff_profile_b_f32, f32, "_f32", onoff_profile_b, rm_physstats_onoff_profile_b_f32, real, (n_on: u32, n_off: u32, tau: f32, s: f32), (1,1_000_001,1.0,1.0), 513, "n_off", "must be at most 1e6");
    row_test!(onoff_q_f32, f32, "_f32", onoff_q, rm_physstats_onoff_q_f32, real, (n_on: u32, n_off: u32, tau: f32, s: f32), (1,1,0.0,1.0), 769, "tau", "must be above 0");
    row_test!(poisson_pmf_new_f64, f64, "", poisson_pmf, rm_physstats_poisson_pmf, real, (n: u32, mu: f64), (1,-1.0), 513, "mu", "must be at least 0");
    row_test!(poisson_cdf_new_f64, f64, "", poisson_cdf, rm_physstats_poisson_cdf, real, (n: u32, mu: f64), (1,-1.0), 513, "mu", "must be at least 0");
    row_test!(poisson_sf_new_f64, f64, "", poisson_sf, rm_physstats_poisson_sf, real, (n: u32, mu: f64), (1,-1.0), 513, "mu", "must be at least 0");
    row_test!(cls_values_new_f64, f64, "", cls_values, rm_physstats_cls_values, triple, (n: u32, s: f64, b: f64), (1,-1.0,1.0), 513, "s", "must be at least 0");
    row_test!(cls_upper_limit_new_f64, f64, "", cls_upper_limit, rm_physstats_cls_upper_limit, real, (n: u32, b: f64, cl: f64), (1,1.0,2.0), 769, "cl", "must be above 0 and below 1");
    row_test!(cls_expected_limits_new_f64, f64, "", cls_expected_limits, rm_physstats_cls_expected_limits, quint, (b: f64, cl: f64), (1.0,2.0), 513, "cl", "must be above 0 and below 1");
    row_test!(discovery_p_value_new_f64, f64, "", discovery_p_value, rm_physstats_discovery_p_value, pair, (n: u32, b: f64), (1,0.0), 513, "b", "must be above 0");
    row_test!(lr_discovery_z_new_f64, f64, "", lr_discovery_z, rm_physstats_lr_discovery_z, real, (n: u32, b: f64), (1,0.0), 513, "b", "must be above 0");
    row_test!(discovery_count_new_f64, f64, "", discovery_count, rm_physstats_discovery_count, count, (b: f64, z: f64), (0.0,1.0), 257, "b", "must be above 0");
    row_test!(fc_acceptance_new_f64, f64, "", fc_acceptance, rm_physstats_fc_acceptance, cpair, (mu: f64, b: f64, cl: f64), (-1.0,1.0,0.9), 257, "mu", "must be at least 0");
    row_test!(fc_interval_new_f64, f64, "", fc_interval, rm_physstats_fc_interval, pair, (n: u32, b: f64, cl: f64, step: f64, mu_max: f64), (1,-1.0,0.9,0.1,5.0), 513, "b", "must be at least 0");
    row_test!(upper_limit_new_f64, f64, "", upper_limit, rm_physstats_upper_limit, real, (n: u32, cl: f64), (1,2.0), 513, "cl", "must be above 0 and below 1");
    row_test!(lower_limit_new_f64, f64, "", lower_limit, rm_physstats_lower_limit, real, (n: u32, cl: f64), (1,2.0), 513, "cl", "must be above 0 and below 1");
    row_test!(central_interval_new_f64, f64, "", central_interval, rm_physstats_central_interval, pair, (n: u32, cl: f64), (1,2.0), 513, "cl", "must be above 0 and below 1");
    row_test!(poisson_pmf_new_f32, f32, "_f32", poisson_pmf, rm_physstats_poisson_pmf_f32, real, (n: u32, mu: f32), (1,-1.0), 513, "mu", "must be at least 0");
    row_test!(poisson_cdf_new_f32, f32, "_f32", poisson_cdf, rm_physstats_poisson_cdf_f32, real, (n: u32, mu: f32), (1,-1.0), 513, "mu", "must be at least 0");
    row_test!(poisson_sf_new_f32, f32, "_f32", poisson_sf, rm_physstats_poisson_sf_f32, real, (n: u32, mu: f32), (1,-1.0), 513, "mu", "must be at least 0");
    row_test!(cls_values_new_f32, f32, "_f32", cls_values, rm_physstats_cls_values_f32, triple, (n: u32, s: f32, b: f32), (1,-1.0,1.0), 513, "s", "must be at least 0");
    row_test!(cls_upper_limit_new_f32, f32, "_f32", cls_upper_limit, rm_physstats_cls_upper_limit_f32, real, (n: u32, b: f32, cl: f32), (1,1.0,2.0), 769, "cl", "must be above 0 and below 1");
    row_test!(cls_expected_limits_new_f32, f32, "_f32", cls_expected_limits, rm_physstats_cls_expected_limits_f32, quint, (b: f32, cl: f32), (1.0,2.0), 513, "cl", "must be above 0 and below 1");
    row_test!(discovery_p_value_new_f32, f32, "_f32", discovery_p_value, rm_physstats_discovery_p_value_f32, pair, (n: u32, b: f32), (1,0.0), 513, "b", "must be above 0");
    row_test!(lr_discovery_z_new_f32, f32, "_f32", lr_discovery_z, rm_physstats_lr_discovery_z_f32, real, (n: u32, b: f32), (1,0.0), 513, "b", "must be above 0");
    row_test!(discovery_count_new_f32, f32, "_f32", discovery_count, rm_physstats_discovery_count_f32, count, (b: f32, z: f32), (0.0,1.0), 257, "b", "must be above 0");
    row_test!(fc_acceptance_new_f32, f32, "_f32", fc_acceptance, rm_physstats_fc_acceptance_f32, cpair, (mu: f32, b: f32, cl: f32), (-1.0,1.0,0.9), 257, "mu", "must be at least 0");
    row_test!(fc_interval_new_f32, f32, "_f32", fc_interval, rm_physstats_fc_interval_f32, pair, (n: u32, b: f32, cl: f32, step: f32, mu_max: f32), (1,-1.0,0.9,0.1,5.0), 513, "b", "must be at least 0");
    row_test!(upper_limit_new_f32, f32, "_f32", upper_limit, rm_physstats_upper_limit_f32, real, (n: u32, cl: f32), (1,2.0), 513, "cl", "must be above 0 and below 1");
    row_test!(lower_limit_new_f32, f32, "_f32", lower_limit, rm_physstats_lower_limit_f32, real, (n: u32, cl: f32), (1,2.0), 513, "cl", "must be above 0 and below 1");
    row_test!(central_interval_new_f32, f32, "_f32", central_interval, rm_physstats_central_interval_f32, pair, (n: u32, cl: f32), (1,2.0), 513, "cl", "must be above 0 and below 1");
    macro_rules! boundary_test {
        ($test:ident, $ty:ty, $export:ident, $suffix:literal) => {
            #[test]
            fn $test() {
                let invoke = |s, b, out, detail| {
                    // SAFETY: Tests supply live writable objects or null pointers, with no overlap.
                    unsafe { $export(s, b, out, detail) }
                };
                let row = include_str!(concat!("../../tests/fixtures/cases", $suffix, ".tsv"))
                    .lines()
                    .filter(|line| {
                        line.starts_with("asimov_discovery_z\t")
                            && line.split('\t').nth(4) == Some("-")
                    })
                    .nth(1)
                    .unwrap();
                let mut args = row.split('\t').nth(2).unwrap().split(',');
                let s: $ty = args.next().unwrap().trim().parse().unwrap();
                let b: $ty = args.next().unwrap().trim().parse().unwrap();
                let expected = ricemath_phys_stats::asimov_discovery_z(s, b).unwrap();
                let sentinel: $ty = -17.0;
                let mut out = sentinel;
                let mut detail = fault_of(&Error::NoValue { reason: "old" }, &[]).detail();
                assert_eq!(invoke(s, b, &raw mut out, &raw mut detail), 0);
                assert_eq!(out.to_bits(), expected.to_bits());
                assert_eq!(detail, RmPhysstatsErrorDetail::zero());
                assert_eq!(invoke(s, b, &raw mut out, core::ptr::null_mut()), 0);
                assert_eq!(out.to_bits(), expected.to_bits());
                let huge = <$ty>::MAX;
                let tiny = <$ty>::MIN_POSITIVE;
                for (s, b, code, field, reason) in [
                    (-1.0, 1.0, 257, c"s", c"must be at least 0"),
                    (1.0, 0.0, 513, c"b", c"must be above 0"),
                    (<$ty>::NAN, 1.0, 257, c"s", c"must be finite"),
                    (huge, tiny, 2, c"", c"s / b is not finite"),
                ] {
                    out = sentinel;
                    assert_eq!(invoke(s, b, &raw mut out, &raw mut detail), code);
                    assert_eq!(out.to_bits(), sentinel.to_bits());
                    assert_eq!(detail.code, code);
                    assert_eq!(detail.set, 0);
                    check_text(detail.field, field);
                    check_text(detail.reason, reason);
                    assert_eq!(invoke(s, b, &raw mut out, core::ptr::null_mut()), code);
                    assert_eq!(out.to_bits(), sentinel.to_bits());
                }
                let null_out = core::ptr::null_mut();
                let null_detail = core::ptr::null_mut();
                assert_eq!(invoke(-1.0, 0.0, null_out, &raw mut detail), 771);
                assert_eq!(detail.code, 771);
                check_text(detail.field, c"out");
                check_text(detail.reason, c"the pointer is null");
                assert_eq!(invoke(1.0, 1.0, null_out, null_detail), 771);
            }
        };
    }
    boundary_test!(boundary_f64, f64, export_f64, "");
    boundary_test!(boundary_f32, f32, export_f32, "_f32");
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmPhysstatsErrorDetail>(), 208);
        macro_rules! offset {
            ($($field:ident: $offset:literal),*) => { $(assert_eq!(core::mem::offset_of!(RmPhysstatsErrorDetail, $field), $offset);)* };
        }
        offset!(code: 0, set: 4, expected: 8, found: 16, index: 24, expected_value: 32, found_value: 40, field: 48, reason: 80);
    }
    #[test]
    fn codes_text_and_fixed_functions() {
        let error = Error::InvalidInput {
            name: "alias",
            reason: "bad",
        };
        let params: &[&[&str]] = &[&["x"], &["y", "alias"], &["alias"]];
        assert_eq!(error_code(&error, params), 513);
        assert_eq!(error_code(&error, &[]), 1);
        let expected = [
            c"ok",
            c"invalid_input",
            c"no_value",
            c"null_pointer",
            c"panic",
            c"unknown_error",
            c"absent_limit",
            c"unknown",
        ];
        for (name, kind) in expected.into_iter().zip(0_i32..) {
            assert_eq!(rm_physstats_error_kind(768 + kind), kind);
            // SAFETY: The function returns static zero-terminated text.
            let actual = unsafe { CStr::from_ptr(rm_physstats_error_kind_name(768 + kind)) };
            assert_eq!(actual, name);
        }
        // SAFETY: The function returns static zero-terminated text.
        let version = unsafe { CStr::from_ptr(rm_physstats_version()) };
        assert_eq!(version.to_bytes(), env!("CARGO_PKG_VERSION").as_bytes());
        let detail = Fault {
            code: 1,
            field: "abcdefghijklmnopqrstuvwxyzabcdé",
            reason: "é",
        }
        .detail();
        check_text(detail.field, c"abcdefghijklmnopqrstuvwxyzabcd");
        check_text(detail.reason, c"é");
        assert_eq!(detail.set, 0);
        assert_eq!([detail.expected, detail.found, detail.index], [0; 3]);
        assert_eq!(detail.expected_value.to_bits(), 0);
        assert_eq!(detail.found_value.to_bits(), 0);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_becomes_fault_without_output() {
        let result: Result<(*mut f64, f64), Fault> = run(&[], &[], || panic!("injected panic"));
        let mut detail = RmPhysstatsErrorDetail::zero();
        // SAFETY: An error contains no output pointer to write.
        let result = unsafe { put(result) };
        // SAFETY: Detail is live, aligned, writable storage.
        assert_eq!(unsafe { finish(result, &raw mut detail) }, 4);
        check_text(detail.reason, c"the library had an internal error");
    }
}
