//! Measured (`_u`) and propagation (`_propagate`) exports for every function with several outputs.
//!
//! The naming and the order of parameters are those of the single-output exports in `scalar_u`.
//! The `out` pointer holds one measured result per output field, in the order of the plain
//! result. An output lost at a jump gets NaN value and standard deviation and an unavailable
//! note; the other outputs stay normal. When every output is lost the call fails and writes
//! nothing. `out_grad` holds the gradients row-major, outputs by inputs; a lost output has a row
//! of NaN.
use crate::scalar_u::{guard, note_of, to_fault};
use crate::uncertain::{
    Item, RmPhysStatsMeasured, RmPhysStatsMeasuredF32, RmPhysStatsMeasuredOut,
    RmPhysStatsMeasuredOutF32, Slot, check_pointers, out_f32, out_f64, resolve,
};
use crate::{RmPhysstatsErrorDetail, fault_of};
use ricemath_phys_stats::Float;
use ricemath_phys_stats::uncertain::{Measured, UncertainError};
use ricemath_phys_stats::{asymptotic, cls, counting, fc_poisson, limits};

/// One precision of one function: the measured and the propagation export.
macro_rules! precision {
    ($doc:literal, $t:ident, $meas:ty, $outty:ty, $conv:ident, $uname:ident, $pname:ident,
     $ufn:expr, $pfn:expr, [$($c:ident),*], [$($r:ident),+], $m:literal) => {
        #[doc = concat!("Measured form of `", $doc, "`: measured real inputs in plain order, then `out`.")]
        /// # Safety
        /// `out` points to one aligned writable result per output field. Only `detail` may be null.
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
                    let fields = $ufn($($c,)* $($r),+).map_err(|e| to_fault(e, plain, 0, 0))?;
                    resolve(fields.map(|f| match f {
                        Ok(u) => Slot::Ready(Item {
                            value: Float::to_f64(u.value),
                            std_dev: Float::to_f64(u.std_dev),
                            note: note_of(u.warning, NAMES),
                        }),
                        Err(_) => Slot::Lost(None),
                    }))
                }));
            let result = result.map(|items| {
                // SAFETY: `out` is not null; the caller guarantees room for one result per field.
                unsafe { out.cast::<[$outty; $m]>().write(items.map($conv)) };
            });
            // SAFETY: The caller guarantees valid detail storage or a null pointer.
            unsafe { crate::finish(result, detail) }
        }
        #[doc = concat!("Propagation form of `", $doc, "`: arrays, optional row-major correlation, full gradients.")]
        /// # Safety
        /// `value` and `std_dev` point to one entry per real input; `corr` is null or points to the
        /// row-major square matrix; `out` has one result per field; `out_grad` is null or has room
        /// for outputs times inputs entries.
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
                    let mat = if corr.is_null() {
                        None
                    } else {
                        // SAFETY: the caller guarantees N * N aligned entries in row-major order.
                        Some(unsafe { corr.cast::<[[$t; N]; N]>().read() })
                    };
                    let fields = $pfn($($c,)* v, s, mat.as_ref())
                        .map_err(|e| to_fault(e, plain, K + 2, K + 3))?;
                    let mut grad = [[<$t>::NAN; N]; $m];
                    for (row, f) in grad.iter_mut().zip(fields.iter()) {
                        if let Ok(p) = f {
                            *row = p.gradient;
                        }
                    }
                    let items = resolve(fields.map(|f| match f {
                        Ok(p) => Slot::Ready(Item {
                            value: Float::to_f64(p.output.value),
                            std_dev: Float::to_f64(p.output.std_dev),
                            note: note_of(p.output.warning, &NAMES),
                        }),
                        Err(_) => Slot::Lost(None),
                    }))?;
                    Ok((items, grad))
                }));
            let result = result.map(|(items, grad)| {
                // SAFETY: `out` is not null; the caller guarantees room for one result per field.
                unsafe { out.cast::<[$outty; $m]>().write(items.map($conv)) };
                if !out_grad.is_null() {
                    // SAFETY: the caller guarantees room for outputs times inputs entries.
                    unsafe { out_grad.cast::<[[$t; N]; $m]>().write(grad) };
                }
            });
            // SAFETY: The caller guarantees valid detail storage or a null pointer.
            unsafe { crate::finish(result, detail) }
        }
    };
}

/// One function in both precisions.
macro_rules! multi {
    ($doc:literal, $mo:ident, $uf:ident, $pf:ident,
     [$u64:ident, $u32:ident, $p64:ident, $p32:ident],
     counts: [$($c:ident),*], reals: [$($r:ident),+], outputs: $m:literal) => {
        precision!($doc, f64, RmPhysStatsMeasured, RmPhysStatsMeasuredOut, out_f64, $u64, $p64,
            $mo::$uf::<f64>, $mo::$pf::<f64>, [$($c),*], [$($r),+], $m);
        precision!($doc, f32, RmPhysStatsMeasuredF32, RmPhysStatsMeasuredOutF32, out_f32, $u32, $p32,
            $mo::$uf::<f32>, $mo::$pf::<f32>, [$($c),*], [$($r),+], $m);
    };
}
// BEGIN GENERATED: tools/gen_capi_uncertain.py
multi!("p_value_from_q", asymptotic, p_value_from_q_u, p_value_from_q_propagate,
    [rm_phys_stats_p_value_from_q_u, rm_phys_stats_p_value_from_q_f32_u, rm_phys_stats_p_value_from_q_propagate, rm_phys_stats_p_value_from_q_f32_propagate],
    counts: [], reals: [q], outputs: 2);
multi!("p_value_q_tilde", asymptotic, p_value_q_tilde_u, p_value_q_tilde_propagate,
    [rm_phys_stats_p_value_q_tilde_u, rm_phys_stats_p_value_q_tilde_f32_u, rm_phys_stats_p_value_q_tilde_propagate, rm_phys_stats_p_value_q_tilde_f32_propagate],
    counts: [], reals: [q, mu_over_sigma], outputs: 2);
multi!("discovery_p_value", counting, discovery_p_value_u, discovery_p_value_propagate,
    [rm_phys_stats_discovery_p_value_u, rm_phys_stats_discovery_p_value_f32_u, rm_phys_stats_discovery_p_value_propagate, rm_phys_stats_discovery_p_value_f32_propagate],
    counts: [n], reals: [b], outputs: 2);
multi!("fc_interval", fc_poisson, fc_interval_u, fc_interval_propagate,
    [rm_phys_stats_fc_interval_u, rm_phys_stats_fc_interval_f32_u, rm_phys_stats_fc_interval_propagate, rm_phys_stats_fc_interval_f32_propagate],
    counts: [n], reals: [b, cl, step, mu_max], outputs: 2);
multi!("central_interval", limits, central_interval_u, central_interval_propagate,
    [rm_phys_stats_central_interval_u, rm_phys_stats_central_interval_f32_u, rm_phys_stats_central_interval_propagate, rm_phys_stats_central_interval_f32_propagate],
    counts: [n], reals: [cl], outputs: 2);
multi!("cls_values", cls, cls_values_u, cls_values_propagate,
    [rm_phys_stats_cls_values_u, rm_phys_stats_cls_values_f32_u, rm_phys_stats_cls_values_propagate, rm_phys_stats_cls_values_f32_propagate],
    counts: [n], reals: [s, b], outputs: 3);
multi!("cls_expected_limits", cls, cls_expected_limits_u, cls_expected_limits_propagate,
    [rm_phys_stats_cls_expected_limits_u, rm_phys_stats_cls_expected_limits_f32_u, rm_phys_stats_cls_expected_limits_propagate, rm_phys_stats_cls_expected_limits_f32_propagate],
    counts: [], reals: [b, cl], outputs: 5);
// END GENERATED
