//! Measured (`_u`) and propagation (`_propagate`) exports for every single-output scalar function.
//!
//! Each function has four exports: `rm_phys_stats_<name>_u`, `rm_phys_stats_<name>_f32_u`,
//! `rm_phys_stats_<name>_propagate` and `rm_phys_stats_<name>_f32_propagate`. Count inputs keep
//! their plain position and come first; each real input becomes a measured pair (`_u`) or an entry
//! of the `value` and `std_dev` arrays (`_propagate`). The output pointer and the optional
//! `detail` come last. Nothing is written to a caller output unless the call succeeds.
//! The note of a result names the real input by its one-based position among the real inputs.
use crate::uncertain::{
    NOTE_NEAR_LIMIT, RM_PHYS_STATS_BAD_CORRELATION, RM_PHYS_STATS_BAD_STD_DEV,
    RM_PHYS_STATS_UNAVAILABLE, RmPhysStatsMeasured, RmPhysStatsMeasuredF32, RmPhysStatsMeasuredOut,
    RmPhysStatsMeasuredOutF32, check_pointers, encode_note,
};
use crate::{Fault, RmPhysstatsErrorDetail, fault_of};
use ricemath_phys_stats::uncertain::{Measured, Uncertain, UncertainError, Warning};
use ricemath_phys_stats::{asimov, asymptotic, cls, counting, lee, limits, normal, onoff, poisson};

/// Note of a warning: `near_limit` and the one-based position among the real inputs.
pub(crate) fn note_of(warning: Option<Warning>, names: &[&str]) -> i32 {
    warning.map_or(0, |w| {
        encode_note(NOTE_NEAR_LIMIT, names.iter().position(|n| *n == w.input))
    })
}

fn at(kind: i32, position: usize, field: &'static str, reason: &'static str) -> Fault {
    let p = i32::try_from(position).unwrap_or(0);
    Fault {
        code: kind.saturating_add(p.saturating_mul(256)),
        field,
        reason,
    }
}

/// Map an uncertain error to a fault. `plain` lists the argument names of each C parameter;
/// `std_dev_position` is the one-based position that reports a bad deviation (zero: the
/// position of the named input in `plain`).
pub(crate) fn to_fault(
    e: UncertainError,
    plain: &[&[&str]],
    std_dev_position: usize,
    correlation_position: usize,
) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => {
            let position = if std_dev_position == 0 {
                plain
                    .iter()
                    .zip(1_usize..)
                    .find(|(names, _)| names.contains(&input))
                    .map_or(0, |(_, p)| p)
            } else {
                std_dev_position
            };
            at(
                RM_PHYS_STATS_BAD_STD_DEV,
                position,
                "std_dev",
                "std_dev is negative, infinite or NaN",
            )
        }
        UncertainError::BadCorrelation { reason } => at(
            RM_PHYS_STATS_BAD_CORRELATION,
            correlation_position,
            "correlation",
            reason,
        ),
        UncertainError::Unavailable(u) => at(RM_PHYS_STATS_UNAVAILABLE, 0, "", u.reason),
        UncertainError::Plain(p) => fault_of(&p, plain),
        _ => at(
            crate::RM_PHYSSTATS_UNKNOWN_ERROR,
            0,
            "",
            "unknown uncertainty error",
        ),
    }
}

/// Run a call and turn a panic into a fault (std builds).
pub(crate) fn guard<R>(call: impl FnOnce() -> Result<R, Fault>) -> Result<R, Fault> {
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).unwrap_or(Err(Fault {
            code: crate::RM_PHYSSTATS_PANIC,
            field: "",
            reason: "the library had an internal error",
        }));
    #[cfg(not(feature = "std"))]
    let result = call();
    result
}

fn out64(u: Uncertain<f64>, names: &[&str]) -> RmPhysStatsMeasuredOut {
    RmPhysStatsMeasuredOut {
        value: u.value,
        std_dev: u.std_dev,
        note: note_of(u.warning, names),
        reserved: 0,
    }
}

fn out32(u: Uncertain<f32>, names: &[&str]) -> RmPhysStatsMeasuredOutF32 {
    RmPhysStatsMeasuredOutF32 {
        value: u.value,
        std_dev: u.std_dev,
        note: note_of(u.warning, names),
    }
}

/// One precision of one function: the measured and the propagation export.
macro_rules! precision {
    ($doc:literal, $t:ty, $meas:ty, $outty:ty, $mk:ident, $uname:ident, $pname:ident,
     $ufn:expr, $pfn:expr, [$($c:ident),*], [$($r:ident),+]) => {
        #[doc = concat!("Measured form of `", $doc, "`: measured real inputs in plain order, then `out`.")]
        /// # Safety
        /// Pointers must be aligned, writable and non-overlapping. Only `detail` may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $uname(
            $($c: u32,)* $($r: $meas,)* out: *mut $outty, detail: *mut RmPhysstatsErrorDetail,
        ) -> i32 {
            const NAMES: &[&str] = &[$(stringify!($r)),+];
            let plain: &[&[&str]] = &[$(&[stringify!($c)][..],)* $(&[stringify!($r)][..],)+ &["out"][..]];
            let result = check_pointers(&[$((false, stringify!($c)),)* $((false, stringify!($r)),)+ (out.is_null(), "out")])
                .and_then(|()| guard(|| {
                    $(let $r = Measured::new($r.value, $r.std_dev)
                        .map_err(|_| to_fault(UncertainError::BadStdDev { input: stringify!($r) }, plain, 0, 0))?;)+
                    $ufn($($c,)* $($r),+)
                        .map(|u| $mk(u, NAMES))
                        .map_err(|e| to_fault(e, plain, 0, 0))
                }));
            let result = result.map(|item| {
                // SAFETY: `out` is not null; the caller guarantees writable, aligned storage.
                unsafe { out.write(item) };
            });
            // SAFETY: The caller guarantees valid detail storage or a null pointer.
            unsafe { crate::finish(result, detail) }
        }
        #[doc = concat!("Propagation form of `", $doc, "`: arrays, optional row-major correlation, full gradient.")]
        /// # Safety
        /// `value` and `std_dev` point to one entry per real input; `corr` is null or points to the
        /// row-major square matrix; `out_grad` is null or has room for one entry per real input.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $pname(
            $($c: u32,)* value: *const $t, std_dev: *const $t, corr: *const $t,
            out: *mut $outty, out_grad: *mut $t, detail: *mut RmPhysstatsErrorDetail,
        ) -> i32 {
            const N: usize = [$(stringify!($r)),+].len();
            const NAMES: [&str; N] = [$(stringify!($r)),+];
            const K: usize = ["", $(stringify!($c)),*].len() - 1;
            let plain: &[&[&str]] = &[$(&[stringify!($c)][..],)* &NAMES[..], &[], &[], &["out"][..]];
            let result = check_pointers(&[$((false, stringify!($c)),)*
                (value.is_null(), "value"), (std_dev.is_null(), "std_dev"), (false, "corr"), (out.is_null(), "out")])
                .and_then(|()| guard(|| {
                    // SAFETY: both arrays are not null; the caller guarantees N aligned entries.
                    let (v, s) = unsafe { (value.cast::<[$t; N]>().read(), std_dev.cast::<[$t; N]>().read()) };
                    let m = if corr.is_null() {
                        None
                    } else {
                        // SAFETY: the caller guarantees N * N aligned entries in row-major order.
                        Some(unsafe { corr.cast::<[[$t; N]; N]>().read() })
                    };
                    $pfn($($c,)* v, s, m.as_ref())
                        .map_err(|e| to_fault(e, plain, K + 2, K + 3))
                }));
            let result = result.map(|p| {
                // SAFETY: `out` is not null; the caller guarantees writable, aligned storage.
                unsafe { out.write($mk(p.output, &NAMES)) };
                if !out_grad.is_null() {
                    // SAFETY: the caller guarantees room for N aligned entries.
                    unsafe { out_grad.cast::<[$t; N]>().write(p.gradient) };
                }
            });
            // SAFETY: The caller guarantees valid detail storage or a null pointer.
            unsafe { crate::finish(result, detail) }
        }
    };
}

/// One function in both precisions.
macro_rules! scalar {
    ($doc:literal, $m:ident, $uf:ident, $pf:ident,
     [$u64:ident, $u32:ident, $p64:ident, $p32:ident],
     counts: [$($c:ident),*], reals: [$($r:ident),+]) => {
        precision!($doc, f64, RmPhysStatsMeasured, RmPhysStatsMeasuredOut, out64, $u64, $p64,
            $m::$uf::<f64>, $m::$pf::<f64>, [$($c),*], [$($r),+]);
        precision!($doc, f32, RmPhysStatsMeasuredF32, RmPhysStatsMeasuredOutF32, out32, $u32, $p32,
            $m::$uf::<f32>, $m::$pf::<f32>, [$($c),*], [$($r),+]);
    };
}
// BEGIN GENERATED: tools/gen_capi_uncertain.py
scalar!("asimov_discovery_z", asimov, asimov_discovery_z_u, asimov_discovery_z_propagate,
    [rm_phys_stats_asimov_discovery_z_u, rm_phys_stats_asimov_discovery_z_f32_u, rm_phys_stats_asimov_discovery_z_propagate, rm_phys_stats_asimov_discovery_z_f32_propagate],
    counts: [], reals: [s, b]);
scalar!("asimov_discovery_z_unc", asimov, asimov_discovery_z_unc_u, asimov_discovery_z_unc_propagate,
    [rm_phys_stats_asimov_discovery_z_unc_u, rm_phys_stats_asimov_discovery_z_unc_f32_u, rm_phys_stats_asimov_discovery_z_unc_propagate, rm_phys_stats_asimov_discovery_z_unc_f32_propagate],
    counts: [], reals: [s, b, sigma_b]);
scalar!("asimov_exclusion_z", asimov, asimov_exclusion_z_u, asimov_exclusion_z_propagate,
    [rm_phys_stats_asimov_exclusion_z_u, rm_phys_stats_asimov_exclusion_z_f32_u, rm_phys_stats_asimov_exclusion_z_propagate, rm_phys_stats_asimov_exclusion_z_f32_propagate],
    counts: [], reals: [s, b]);
scalar!("normal_sf", normal, normal_sf_u, normal_sf_propagate,
    [rm_phys_stats_normal_sf_u, rm_phys_stats_normal_sf_f32_u, rm_phys_stats_normal_sf_propagate, rm_phys_stats_normal_sf_f32_propagate],
    counts: [], reals: [z]);
scalar!("normal_cdf", normal, normal_cdf_u, normal_cdf_propagate,
    [rm_phys_stats_normal_cdf_u, rm_phys_stats_normal_cdf_f32_u, rm_phys_stats_normal_cdf_propagate, rm_phys_stats_normal_cdf_f32_propagate],
    counts: [], reals: [z]);
scalar!("z_from_p", normal, z_from_p_u, z_from_p_propagate,
    [rm_phys_stats_z_from_p_u, rm_phys_stats_z_from_p_f32_u, rm_phys_stats_z_from_p_propagate, rm_phys_stats_z_from_p_f32_propagate],
    counts: [], reals: [p]);
scalar!("cls_from_q", asymptotic, cls_from_q_u, cls_from_q_propagate,
    [rm_phys_stats_cls_from_q_u, rm_phys_stats_cls_from_q_f32_u, rm_phys_stats_cls_from_q_propagate, rm_phys_stats_cls_from_q_f32_propagate],
    counts: [], reals: [q, q_asimov]);
scalar!("expected_cls_limit", asymptotic, expected_cls_limit_u, expected_cls_limit_propagate,
    [rm_phys_stats_expected_cls_limit_u, rm_phys_stats_expected_cls_limit_f32_u, rm_phys_stats_expected_cls_limit_propagate, rm_phys_stats_expected_cls_limit_f32_propagate],
    counts: [], reals: [sigma, cl, n_sigma]);
scalar!("gross_vitells_p_global", lee, gross_vitells_p_global_u, gross_vitells_p_global_propagate,
    [rm_phys_stats_gross_vitells_p_global_u, rm_phys_stats_gross_vitells_p_global_f32_u, rm_phys_stats_gross_vitells_p_global_propagate, rm_phys_stats_gross_vitells_p_global_f32_propagate],
    counts: [], reals: [q, n_ref, q_ref]);
scalar!("trials_factor", lee, trials_factor_u, trials_factor_propagate,
    [rm_phys_stats_trials_factor_u, rm_phys_stats_trials_factor_f32_u, rm_phys_stats_trials_factor_propagate, rm_phys_stats_trials_factor_f32_propagate],
    counts: [], reals: [q, n_ref, q_ref]);
scalar!("sidak_p_global", lee, sidak_p_global_u, sidak_p_global_propagate,
    [rm_phys_stats_sidak_p_global_u, rm_phys_stats_sidak_p_global_f32_u, rm_phys_stats_sidak_p_global_propagate, rm_phys_stats_sidak_p_global_f32_propagate],
    counts: [], reals: [p_local, trials]);
scalar!("li_ma_z", onoff, li_ma_z_u, li_ma_z_propagate,
    [rm_phys_stats_li_ma_z_u, rm_phys_stats_li_ma_z_f32_u, rm_phys_stats_li_ma_z_propagate, rm_phys_stats_li_ma_z_f32_propagate],
    counts: [n_on, n_off], reals: [alpha]);
scalar!("onoff_profile_b", onoff, onoff_profile_b_u, onoff_profile_b_propagate,
    [rm_phys_stats_onoff_profile_b_u, rm_phys_stats_onoff_profile_b_f32_u, rm_phys_stats_onoff_profile_b_propagate, rm_phys_stats_onoff_profile_b_f32_propagate],
    counts: [n_on, n_off], reals: [tau, s]);
scalar!("onoff_q", onoff, onoff_q_u, onoff_q_propagate,
    [rm_phys_stats_onoff_q_u, rm_phys_stats_onoff_q_f32_u, rm_phys_stats_onoff_q_propagate, rm_phys_stats_onoff_q_f32_propagate],
    counts: [n_on, n_off], reals: [tau, s]);
scalar!("poisson_pmf", poisson, poisson_pmf_u, poisson_pmf_propagate,
    [rm_phys_stats_poisson_pmf_u, rm_phys_stats_poisson_pmf_f32_u, rm_phys_stats_poisson_pmf_propagate, rm_phys_stats_poisson_pmf_f32_propagate],
    counts: [n], reals: [mu]);
scalar!("poisson_cdf", poisson, poisson_cdf_u, poisson_cdf_propagate,
    [rm_phys_stats_poisson_cdf_u, rm_phys_stats_poisson_cdf_f32_u, rm_phys_stats_poisson_cdf_propagate, rm_phys_stats_poisson_cdf_f32_propagate],
    counts: [n], reals: [mu]);
scalar!("poisson_sf", poisson, poisson_sf_u, poisson_sf_propagate,
    [rm_phys_stats_poisson_sf_u, rm_phys_stats_poisson_sf_f32_u, rm_phys_stats_poisson_sf_propagate, rm_phys_stats_poisson_sf_f32_propagate],
    counts: [n], reals: [mu]);
scalar!("cls_upper_limit", cls, cls_upper_limit_u, cls_upper_limit_propagate,
    [rm_phys_stats_cls_upper_limit_u, rm_phys_stats_cls_upper_limit_f32_u, rm_phys_stats_cls_upper_limit_propagate, rm_phys_stats_cls_upper_limit_f32_propagate],
    counts: [n], reals: [b, cl]);
scalar!("lr_discovery_z", counting, lr_discovery_z_u, lr_discovery_z_propagate,
    [rm_phys_stats_lr_discovery_z_u, rm_phys_stats_lr_discovery_z_f32_u, rm_phys_stats_lr_discovery_z_propagate, rm_phys_stats_lr_discovery_z_f32_propagate],
    counts: [n], reals: [b]);
scalar!("upper_limit", limits, upper_limit_u, upper_limit_propagate,
    [rm_phys_stats_upper_limit_u, rm_phys_stats_upper_limit_f32_u, rm_phys_stats_upper_limit_propagate, rm_phys_stats_upper_limit_f32_propagate],
    counts: [n], reals: [cl]);
scalar!("lower_limit", limits, lower_limit_u, lower_limit_propagate,
    [rm_phys_stats_lower_limit_u, rm_phys_stats_lower_limit_f32_u, rm_phys_stats_lower_limit_propagate, rm_phys_stats_lower_limit_f32_propagate],
    counts: [n], reals: [cl]);
// END GENERATED
