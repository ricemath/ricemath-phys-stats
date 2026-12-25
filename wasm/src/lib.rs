//! Numbered WebAssembly calls for physics counting statistics.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_phys_stats::{self as stats, Float};
use ricemath_phys_stats_capi::{self as capi, RmPhysstatsErrorDetail};
/// A malformed numbered call.
pub const RM_PHYSSTATS_WASM_BAD_CALL: i32 = 100;
const MAX_VALUES: usize = 16_777_216;
/// A transport error or a core error with the C parameter mapping.
#[derive(Debug)]
pub enum Fault {
    /// Invalid function number, argument representation or list length.
    BadCall(&'static str),
    /// A core failure described by the C library.
    Core(capi::Fault),
    /// An uncertainty failure: full code, field and reason text.
    Uncertain(i32, &'static str, &'static str),
}
macro_rules! input {
    (real, $v:expr, $t:ty) => {
        <$t>::from_f64($v)
    };
    (count, $v:expr, $t:ty) => {
        count($v)?
    };
}
macro_rules! output {
    (real, $v:expr) => {
        vec![$v.to_f64()]
    };
    (array, $v:expr) => {
        $v.map(Float::to_f64).to_vec()
    };
    (count, $v:expr) => {
        vec![f64::from($v)]
    };
    (counts, $v:expr) => {
        $v.map(f64::from).to_vec()
    };
}
// Decode exactly, without a float-to-integer cast or rounding integer arguments.
fn count(v: f64) -> Result<u32, Fault> {
    if !v.is_finite() || v < 0.0 || v > f64::from(u32::MAX) {
        return Err(Fault::BadCall("count must be a uint32"));
    }
    let (mut lo, mut hi) = (0_u32, u32::MAX);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if f64::from(mid) < v {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if (f64::from(lo) - v).abs() > 0.0 {
        return Err(Fault::BadCall("count must be integral"));
    }
    Ok(lo)
}
macro_rules! functions {
    ($($id:literal: $name:ident ($($p:ident: $kind:ident),+) => $shape:ident;)+) => {
        /// Function numbers in C export declaration order.
        pub const FUNCTION_NAMES: [&CStr; 47] = [$({
            const NAME: &str = concat!(stringify!($name), "\0");
            match CStr::from_bytes_with_nul(NAME.as_bytes()) { Ok(n) => n, Err(_) => c"" }
        }),+, c"cash", c"cstat", c"cstat_expected", c"wstat", c"count_ratio_interval", c"hardness_ratio_interval"];
        /// Dispatch a core call, replacing the result list. No formulas live here.
        /// # Errors
        /// Returns `BadCall` for malformed calls and `Core` for mathematical errors.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            if args.len() > MAX_VALUES { return Err(Fault::BadCall("argument list too long")); }
            match function {
                $($id => {
                    let [$($p),+] = args else { return Err(Fault::BadCall("wrong argument count")); };
                    let value = stats::$name($(input!($kind, *$p, T)),+)
                        .map_err(|e| Fault::Core(capi::fault_of(&e, &[$(&[stringify!($p)]),+])))?;
                    *out = output!($shape, value);
                    Ok(())
                },)+
                _ => call_array::<T>(function, args, out),
            }
        }
    };
}
functions! {
    0: asimov_discovery_z (s: real, b: real) => real;
    1: asimov_discovery_z_unc (s: real, b: real, sigma_b: real) => real;
    2: asimov_exclusion_z (s: real, b: real) => real;
    3: normal_sf (z: real) => real;
    4: normal_cdf (z: real) => real;
    5: z_from_p (p: real) => real;
    6: p_value_from_q (q: real) => array;
    7: p_value_q_tilde (q: real, mu_over_sigma: real) => array;
    8: cls_from_q (q: real, q_asimov: real) => real;
    9: expected_cls_limit (sigma: real, cl: real, n_sigma: real) => real;
    10: gross_vitells_p_global (q: real, n_ref: real, q_ref: real) => real;
    11: trials_factor (q: real, n_ref: real, q_ref: real) => real;
    12: sidak_p_global (p_local: real, trials: real) => real;
    13: li_ma_z (n_on: count, n_off: count, alpha: real) => real;
    14: onoff_profile_b (n_on: count, n_off: count, tau: real, s: real) => real;
    15: onoff_q (n_on: count, n_off: count, tau: real, s: real) => real;
    16: poisson_pmf (n: count, mu: real) => real;
    17: poisson_cdf (n: count, mu: real) => real;
    18: poisson_sf (n: count, mu: real) => real;
    19: cls_values (n: count, s: real, b: real) => array;
    20: cls_upper_limit (n: count, b: real, cl: real) => real;
    21: cls_expected_limits (b: real, cl: real) => array;
    22: discovery_p_value (n: count, b: real) => array;
    23: lr_discovery_z (n: count, b: real) => real;
    24: discovery_count (b: real, z: real) => count;
    25: fc_acceptance (mu: real, b: real, cl: real) => counts;
    26: fc_interval (n: count, b: real, cl: real, step: real, mu_max: real) => array;
    27: upper_limit (n: count, cl: real) => real;
    28: lower_limit (n: count, cl: real) => real;
    29: central_interval (n: count, cl: real) => array;
    30: beta_cdf (x: real, a: real, b: real) => real;
    31: beta_quantile (p: real, a: real, b: real) => real;
    32: fraction_interval_bayes (k: count, n: count, cl: real, prior_a: real, prior_b: real) => array;
    33: fraction_median_bayes (k: count, n: count, prior_a: real, prior_b: real) => real;
    34: fraction_interval_exact (k: count, n: count, cl: real) => array;
    35: fraction_interval_wilson (k: count, n: count, cl: real) => array;
    36: onoff_p_bi (n_on: count, n_off: count, tau: real) => real;
    37: onoff_z_bi (n_on: count, n_off: count, tau: real) => real;
    38: fc_gauss_acceptance (m: real, cl: real) => array;
    39: fc_gauss_interval (x: real, cl: real) => array;
    40: fc_gauss_interval_sigma (x: real, sigma: real, cl: real) => array;
}
// Decode a list of counts, each exactly.
fn counts_of(values: &[f64]) -> Result<Vec<u32>, Fault> {
    values.iter().map(|v| count(*v)).collect()
}
fn reals_of<T: Float>(values: &[f64]) -> Vec<T> {
    values.iter().map(|v| T::from_f64(*v)).collect()
}
// The ratio functions: eight numbers, see the comment above `call_array`.
fn call_ratio<T: Float>(function: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
    let fault = |e: stats::Error, names: &[&[&str]]| Fault::Core(capi::fault_of(&e, names));
        let [a, b, ea, eb, cl, method, pa, pb] = args else {
            return Err(Fault::BadCall("wrong argument count"));
        };
        let method = match count(*method)? {
            0 => stats::RatioMethod::Exact,
            1 => stats::RatioMethod::Wilson,
            2 => stats::RatioMethod::Bayes {
                prior_a: T::from_f64(*pa),
                prior_b: T::from_f64(*pb),
            },
            _ => return Err(Fault::BadCall("method must be 0, 1 or 2")),
        };
        let (a, b) = (count(*a)?, count(*b)?);
        let (ea, eb, cl) = (T::from_f64(*ea), T::from_f64(*eb), T::from_f64(*cl));
        if function == 45 {
            let names: &[&[&str]] = &[
                &["a"],
                &["b"],
                &["exposure_a"],
                &["exposure_b"],
                &["cl"],
                &[],
                &["prior_a"],
                &["prior_b"],
            ];
            let (low, high) = stats::count_ratio_interval(a, b, ea, eb, cl, method)
                .map_err(|e| fault(e, names))?;
            match high {
                Some(h) => vec![low.to_f64(), h.to_f64(), 1.0],
                None => vec![low.to_f64(), f64::NAN, 0.0],
            }
        } else {
            let names: &[&[&str]] = &[
                &["hard"],
                &["soft"],
                &["exposure_hard"],
                &["exposure_soft"],
                &["cl"],
                &[],
                &["prior_a"],
                &["prior_b"],
            ];
            stats::hardness_ratio_interval(a, b, ea, eb, cl, method)
                .map_err(|e| fault(e, names))?
                .map(Float::to_f64)
                .to_vec()
        }
}
// The functions that take lists of bins. The argument list is flat: `cash` (41) and `cstat` (42)
// take the counts, then the model, of equal length; `cstat_expected` (43) takes the model;
// `wstat` (44) takes tau, then the on counts, the off counts and the signal model, of equal length.
// `count_ratio_interval` (45) and `hardness_ratio_interval` (46) take a, b, exposure_a, exposure_b, cl,
// the method (0 exact, 1 Wilson, 2 Bayes) and the two prior parameters (ignored but for method 2).
// Function 45 gives low, high and has_high (0 when the upper limit does not exist: high is then NaN).
fn call_array<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("argument list too long"));
    }
    let fault = |e: stats::Error, names: &[&[&str]]| Fault::Core(capi::fault_of(&e, names));
    let shape = Fault::BadCall("the lists must have the same length");
    let value = match function {
        41 | 42 => {
            let (counts, model) = args.split_at(args.len() / 2);
            if counts.len() != model.len() {
                return Err(shape);
            }
            let (counts, model) = (counts_of(counts)?, reals_of::<T>(model));
            let names: &[&[&str]] = &[&["counts"], &["model"]];
            let r = if function == 41 {
                stats::cash(&counts, &model)
            } else {
                stats::cstat(&counts, &model)
            };
            vec![r.map_err(|e| fault(e, names))?.to_f64()]
        }
        43 => {
            let r = stats::cstat_expected(&reals_of::<T>(args));
            r.map_err(|e| fault(e, &[&["model"]]))?
                .map(Float::to_f64)
                .to_vec()
        }
        44 => {
            let ([tau], rest) = args.split_at(args.len().min(1)) else {
                return Err(Fault::BadCall("wstat needs tau and the lists"));
            };
            let third = rest.len() / 3;
            if third * 3 != rest.len() {
                return Err(shape);
            }
            let (on, rest) = rest.split_at(third);
            let (off, model) = rest.split_at(third);
            let names: &[&[&str]] = &[
                &["on_counts"],
                &["off_counts"],
                &["tau"],
                &["model_signal", "s"],
            ];
            let r = stats::wstat(
                &counts_of(on)?,
                &counts_of(off)?,
                T::from_f64(*tau),
                &reals_of::<T>(model),
            );
            vec![r.map_err(|e| fault(e, names))?.to_f64()]
        }
        45 | 46 => call_ratio::<T>(function, args)?,
        _ => return Err(Fault::BadCall("unknown function number")),
    };
    *out = value;
    Ok(())
}
use stats::uncertain::{Propagated, Unavailable, UncertainError};
// Map an uncertainty error; `plain` lists the argument names in plain order.
fn uerr(e: UncertainError, plain: &[&[&str]]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => {
            let pos = plain
                .iter()
                .position(|n| n.contains(&input))
                .map_or(0, |p| p + 1);
            Fault::Uncertain(
                6 + 256 * i32::try_from(pos).unwrap_or(0),
                "std_dev",
                "std_dev is negative, infinite or NaN",
            )
        }
        UncertainError::BadCorrelation { reason } => Fault::Uncertain(7, "correlation", reason),
        UncertainError::Unavailable(u) => Fault::Uncertain(8, "", u.reason),
        UncertainError::Plain(p) => Fault::Core(capi::fault_of(&p, plain)),
        _ => Fault::BadCall("unknown uncertainty error"),
    }
}
// Write value, deviation, note and gradient of each output. The note is the position of the
// warned real input, or -1. A lost output has NaN entries, note -2 and a reason.
fn emit<T: Float, const N: usize>(
    fields: &[Result<Propagated<T, N>, Unavailable>],
    names: &[&str],
    out: &mut Vec<f64>,
    reasons: &mut Vec<&'static str>,
) -> Result<(), Fault> {
    let mut any = false;
    for f in fields {
        match f {
            Ok(p)
                if p.output.value.to_f64().is_finite() && p.output.std_dev.to_f64().is_finite() =>
            {
                any = true;
                let note = p
                    .output
                    .warning
                    .and_then(|w| names.iter().position(|n| *n == w.input));
                out.push(p.output.value.to_f64());
                out.push(p.output.std_dev.to_f64());
                out.push(note.map_or(-1.0, |i| f64::from(u32::try_from(i).unwrap_or(0))));
                out.extend(p.gradient.iter().map(|g| g.to_f64()));
                reasons.push("");
            }
            other => {
                let reason = other
                    .as_ref()
                    .err()
                    .map_or("the output is not finite", |u| u.reason);
                out.extend([f64::NAN, f64::NAN, -2.0]);
                out.extend([f64::NAN; N]);
                reasons.push(reason);
            }
        }
    }
    if any {
        Ok(())
    } else {
        Err(Fault::Uncertain(8, "", "every output is unavailable"))
    }
}
macro_rules! fields {
    (single, $m:ident, $f:ident, ($($c:ident),*), $v:ident, $s:ident, $plain:ident) => {
        [Ok::<_, Unavailable>(stats::$m::$f::<T>($($c,)* $v, $s, None).map_err(|e| uerr(e, $plain))?)]
    };
    (multi, $m:ident, $f:ident, ($($c:ident),*), $v:ident, $s:ident, $plain:ident) => {
        stats::$m::$f::<T>($($c,)* $v, $s, None).map_err(|e| uerr(e, $plain))?
    };
}
macro_rules! ufunctions {
    ($($id:literal: $m:ident :: $f:ident [$($c:ident),*] [$($r:ident),+] => $shape:ident;)+) => {
        /// Dispatch a measured call. Arguments are the counts, then a value and a deviation for
        /// each real input. Each output adds value, deviation, note and gradient to `out`.
        /// # Errors
        /// Returns `BadCall` for malformed calls and a core or uncertainty fault otherwise.
        pub fn call_u<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>, reasons: &mut Vec<&'static str>) -> Result<(), Fault> {
            out.clear();
            reasons.clear();
            if args.len() > MAX_VALUES { return Err(Fault::BadCall("argument list too long")); }
            match function {
                $($id => {
                    const K: usize = ["", $(stringify!($c)),*].len() - 1;
                    const N: usize = [$(stringify!($r)),+].len();
                    const NAMES: [&str; N] = [$(stringify!($r)),+];
                    let plain: &[&[&str]] = &[$(&[stringify!($c)][..],)* $(&[stringify!($r)][..]),+];
                    if args.len() != K + 2 * N { return Err(Fault::BadCall("wrong argument count")); }
                    let mut it = args.iter().copied();
                    $(let $c = count(it.next().unwrap_or(0.0))?;)*
                    let mut v = [T::from_f64(0.0); N];
                    let mut s = v;
                    for (vv, ss) in v.iter_mut().zip(s.iter_mut()) {
                        *vv = T::from_f64(it.next().unwrap_or(0.0));
                        *ss = T::from_f64(it.next().unwrap_or(0.0));
                    }
                    let fields = fields!($shape, $m, $f, ($($c),*), v, s, plain);
                    let result = emit(&fields, &NAMES, out, reasons);
                    if result.is_err() { out.clear(); reasons.clear(); }
                    result
                },)+
                _ => Err(Fault::BadCall("function has no measured form")),
            }
        }
    };
}
ufunctions! {
    0: asimov::asimov_discovery_z_propagate [] [s, b] => single;
    1: asimov::asimov_discovery_z_unc_propagate [] [s, b, sigma_b] => single;
    2: asimov::asimov_exclusion_z_propagate [] [s, b] => single;
    3: normal::normal_sf_propagate [] [z] => single;
    4: normal::normal_cdf_propagate [] [z] => single;
    5: normal::z_from_p_propagate [] [p] => single;
    6: asymptotic::p_value_from_q_propagate [] [q] => multi;
    7: asymptotic::p_value_q_tilde_propagate [] [q, mu_over_sigma] => multi;
    8: asymptotic::cls_from_q_propagate [] [q, q_asimov] => single;
    9: asymptotic::expected_cls_limit_propagate [] [sigma, cl, n_sigma] => single;
    10: lee::gross_vitells_p_global_propagate [] [q, n_ref, q_ref] => single;
    11: lee::trials_factor_propagate [] [q, n_ref, q_ref] => single;
    12: lee::sidak_p_global_propagate [] [p_local, trials] => single;
    13: onoff::li_ma_z_propagate [n_on, n_off] [alpha] => single;
    14: onoff::onoff_profile_b_propagate [n_on, n_off] [tau, s] => single;
    15: onoff::onoff_q_propagate [n_on, n_off] [tau, s] => single;
    16: poisson::poisson_pmf_propagate [n] [mu] => single;
    17: poisson::poisson_cdf_propagate [n] [mu] => single;
    18: poisson::poisson_sf_propagate [n] [mu] => single;
    19: cls::cls_values_propagate [n] [s, b] => multi;
    20: cls::cls_upper_limit_propagate [n] [b, cl] => single;
    21: cls::cls_expected_limits_propagate [] [b, cl] => multi;
    22: counting::discovery_p_value_propagate [n] [b] => multi;
    23: counting::lr_discovery_z_propagate [n] [b] => single;
    26: fc_poisson::fc_interval_propagate [n] [b, cl, step, mu_max] => multi;
    27: limits::upper_limit_propagate [n] [cl] => single;
    28: limits::lower_limit_propagate [n] [cl] => single;
    29: limits::central_interval_propagate [n] [cl] => multi;
}
fn zero_detail() -> RmPhysstatsErrorDetail {
    RmPhysstatsErrorDetail {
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
struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    reasons: Vec<&'static str>,
    detail: RmPhysstatsErrorDetail,
}
std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), result: Vec::new(), reasons: Vec::new(), detail: zero_detail() });
}
fn put_text<const N: usize>(out: &mut [core::ffi::c_char; N], value: &str) {
    for (slot, byte) in out.iter_mut().zip(value.bytes().take(N.saturating_sub(1))) {
        *slot = core::ffi::c_char::from_ne_bytes([byte]);
    }
}
fn failure(fault: Fault) -> RmPhysstatsErrorDetail {
    match fault {
        Fault::Core(f) => f.detail(),
        Fault::Uncertain(code, field, reason) => {
            let mut detail = zero_detail();
            detail.code = code;
            put_text(&mut detail.field, field);
            put_text(&mut detail.reason, reason);
            detail
        }
        Fault::BadCall(reason) => {
            let mut detail = capi::fault_of(&stats::Error::NoValue { reason }, &[]).detail();
            detail.code = RM_PHYSSTATS_WASM_BAD_CALL;
            detail
        }
    }
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State {
            args,
            result,
            detail,
            ..
        } = &mut *s;
        *detail = call::<T>(function, args, result).map_or_else(failure, |()| zero_detail());
        detail.code
    })
}
fn run_u<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State {
            args,
            result,
            reasons,
            detail,
        } = &mut *s;
        *detail =
            call_u::<T>(function, args, result, reasons).map_or_else(failure, |()| zero_detail());
        detail.code
    })
}
fn address<T>(p: *const T) -> u32 {
    // WASM32 addresses fit u32; native tests retain the low 32 bits.
    u32::try_from(p.addr() & 0xffff_ffff).unwrap_or(0)
}
macro_rules! export {
    ($($name:ident ($($p:ident: $ty:ty),*) -> $result:ty, $doc:literal, $body:expr;)+) => {$ (
        #[doc = $doc]
        #[must_use]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($p: $ty),*) -> $result { $body }
    )+};
}
export! {
    rm_physstats_wasm_args(count: u32) -> u32, "Zero and resize arguments; return their address, or zero on failure.", {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.result.clear(); s.args.clear();
            if u64::from(count) > 16_777_216 {
                s.detail = failure(Fault::BadCall("argument list too long")); return 0;
            }
            s.detail = zero_detail();
            s.args.resize(usize::try_from(count).unwrap_or(0), 0.0);
            address(s.args.as_ptr())
        })
    };
    rm_physstats_wasm_call(function: u32) -> i32, "Call in f64 precision.", run::<f64>(function);
    rm_physstats_wasm_call_f32(function: u32) -> i32, "Round float arguments to f32; widen results to f64.", run::<f32>(function);
    rm_physstats_wasm_call_u(function: u32) -> i32, "Measured call in f64 precision.", run_u::<f64>(function);
    rm_physstats_wasm_call_u_f32(function: u32) -> i32, "Measured call in f32 precision.", run_u::<f32>(function);
    rm_physstats_wasm_reason_ptr(output: u32) -> u32, "Address of the unavailable reason text of an output.", STATE.with(|s| {
        usize::try_from(output).ok().and_then(|i| s.borrow().reasons.get(i).map(|r| address(r.as_ptr()))).unwrap_or(0)
    });
    rm_physstats_wasm_reason_len(output: u32) -> u32, "Byte length of the unavailable reason text of an output.", STATE.with(|s| {
        usize::try_from(output).ok().and_then(|i| s.borrow().reasons.get(i).map(|r| u32::try_from(r.len()).unwrap_or(0))).unwrap_or(0)
    });
    rm_physstats_wasm_result_ptr() -> u32, "Address of the f64 result list.", STATE.with(|s| address(s.borrow().result.as_ptr()));
    rm_physstats_wasm_result_len() -> u32, "Number of f64 results.", STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0));
    rm_physstats_wasm_error_ptr() -> u32, "Address of the C error detail record.", STATE.with(|s| address(&raw const s.borrow().detail));
    rm_physstats_wasm_function_count() -> u32, "Number of numbered core functions.", 47;
    rm_physstats_wasm_function_name(function: u32) -> u32, "Static C name address, or zero for an unknown number.", {
        usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i)).map_or(0, |n| address(n.as_ptr()))
    };
    rm_physstats_wasm_status_name(status: i32) -> u32, "Static C status name address.", {
        if status == RM_PHYSSTATS_WASM_BAD_CALL { address(c"bad_call".as_ptr()) }
        else if status & 255 == 6 { address(c"bad_std_dev".as_ptr()) }
        else if status & 255 == 7 { address(c"bad_correlation".as_ptr()) }
        else if status & 255 == 8 { address(c"unavailable".as_ptr()) }
        else { address(capi::rm_physstats_error_kind_name(status)) }
    };
    rm_physstats_wasm_version() -> u32, "Static C library version address.", address(capi::rm_physstats_version());
}
#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! check_row {
        ($id:literal, $name:ident, $shape:ident, ($($p:ident: $kind:ident = $value:expr),+)) => {
            #[test]
            fn $name() {
                fn check<T: Float>() {
                    $(let $p = direct!($kind, $value, T);)+
                    let expected = stats::$name($($p),+).unwrap();
                    let expected = output!($shape, expected);
                    let args = [$(f64::from($value)),+];
                    let mut out = vec![99.0];
                    call::<T>($id, &args, &mut out).unwrap();
                    assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
                    STATE.with(|s| s.borrow_mut().args = args.to_vec());
                    assert_eq!(if T::MANTISSA_DIGITS == 24 { rm_physstats_wasm_call_f32($id) } else { rm_physstats_wasm_call($id) }, 0);
                    STATE.with(|s| assert_eq!(s.borrow().detail, zero_detail()));
                    for bad in [&args[..args.len()-1], &[0.0; 6][..]] {
                        STATE.with(|s| s.borrow_mut().args = bad.to_vec());
                        assert_eq!(run::<T>($id), 100);
                        assert_eq!(rm_physstats_wasm_result_len(), 0);
                    }
                    let mut bad = args;
                    *bad.last_mut().unwrap() = f64::NAN;
                    STATE.with(|s| s.borrow_mut().args = bad.to_vec());
                    assert_ne!(run::<T>($id), 0);
                    STATE.with(|s| {
                        let s = s.borrow();
                        assert!(s.result.is_empty());
                        let field = s.detail.field.map(|c| u8::from_ne_bytes(c.to_ne_bytes()));
                        assert_eq!(core::ffi::CStr::from_bytes_until_nul(&field).unwrap().to_bytes(), stringify!($($p),+).split(", ").last().unwrap().as_bytes());
                        assert_eq!(s.detail.code, 1 + 256 * i32::try_from(args.len()).unwrap());
                    });
                }
                check::<f64>(); check::<f32>();
                if $id == 16 {
                    for n in [-1.0, 0.5, f64::NAN, f64::INFINITY, 4_294_967_296.0] {
                        assert!(matches!(call::<f32>(16, &[n, 2.0], &mut vec![]), Err(Fault::BadCall(_))));
                    }
                    assert_eq!(count(-0.0).unwrap(), 0);
                    assert_eq!(count(f64::from(u32::MAX)).unwrap(), u32::MAX);
                    assert!(matches!(call::<f64>(3, &vec![0.0; MAX_VALUES + 1], &mut vec![]), Err(Fault::BadCall(_))));
                }
            }
        };
    }
    macro_rules! direct {
        (real, $v:expr, $t:ty) => {
            <$t>::from_f64($v)
        };
        (count, $v:expr, $t:ty) => {
            $v
        };
    }
    check_row!(0, asimov_discovery_z, real, (s: real = 1.1, b: real = 2.2));
    check_row!(1, asimov_discovery_z_unc, real, (s: real = 1.1, b: real = 2.2, sigma_b: real = 0.3));
    check_row!(2, asimov_exclusion_z, real, (s: real = 1.1, b: real = 2.2));
    check_row!(3, normal_sf, real, (z: real = 1.3));
    check_row!(4, normal_cdf, real, (z: real = 1.3));
    check_row!(5, z_from_p, real, (p: real = 0.1));
    check_row!(6, p_value_from_q, array, (q: real = 4.1));
    check_row!(7, p_value_q_tilde, array, (q: real = 4.1, mu_over_sigma: real = 1.2));
    check_row!(8, cls_from_q, real, (q: real = 4.1, q_asimov: real = 5.2));
    check_row!(9, expected_cls_limit, real, (sigma: real = 1.1, cl: real = 0.9, n_sigma: real = 0.0));
    check_row!(10, gross_vitells_p_global, real, (q: real = 4.1, n_ref: real = 0.2, q_ref: real = 1.1));
    check_row!(11, trials_factor, real, (q: real = 4.1, n_ref: real = 0.2, q_ref: real = 1.1));
    check_row!(12, sidak_p_global, real, (p_local: real = 0.1, trials: real = 2.1));
    check_row!(13, li_ma_z, real, (n_on: count = 15, n_off: count = 40, alpha: real = 0.25));
    check_row!(14, onoff_profile_b, real, (n_on: count = 15, n_off: count = 40, tau: real = 4.1, s: real = 1.1));
    check_row!(15, onoff_q, real, (n_on: count = 15, n_off: count = 40, tau: real = 4.1, s: real = 1.1));
    check_row!(16, poisson_pmf, real, (n: count = 3, mu: real = 2.3));
    check_row!(17, poisson_cdf, real, (n: count = 3, mu: real = 2.3));
    check_row!(18, poisson_sf, real, (n: count = 3, mu: real = 2.3));
    check_row!(19, cls_values, array, (n: count = 3, s: real = 1.1, b: real = 2.2));
    check_row!(20, cls_upper_limit, real, (n: count = 3, b: real = 2.2, cl: real = 0.9));
    check_row!(21, cls_expected_limits, array, (b: real = 2.2, cl: real = 0.9));
    check_row!(22, discovery_p_value, array, (n: count = 3, b: real = 2.2));
    check_row!(23, lr_discovery_z, real, (n: count = 3, b: real = 2.2));
    check_row!(24, discovery_count, count, (b: real = 2.2, z: real = 1.3));
    check_row!(25, fc_acceptance, counts, (mu: real = 2.3, b: real = 2.2, cl: real = 0.9));
    check_row!(26, fc_interval, array, (n: count = 3, b: real = 2.2, cl: real = 0.9, step: real = 1.0, mu_max: real = 10.0));
    check_row!(27, upper_limit, real, (n: count = 3, cl: real = 0.9));
    check_row!(28, lower_limit, real, (n: count = 3, cl: real = 0.9));
    check_row!(29, central_interval, array, (n: count = 3, cl: real = 0.9));
    check_row!(30, beta_cdf, real, (x: real = 0.4, a: real = 2.0, b: real = 3.0));
    check_row!(31, beta_quantile, real, (p: real = 0.4, a: real = 2.0, b: real = 3.0));
    check_row!(32, fraction_interval_bayes, array, (k: count = 3, n: count = 10, cl: real = 0.9, prior_a: real = 1.0, prior_b: real = 1.0));
    check_row!(33, fraction_median_bayes, real, (k: count = 3, n: count = 10, prior_a: real = 1.0, prior_b: real = 1.0));
    check_row!(34, fraction_interval_exact, array, (k: count = 3, n: count = 10, cl: real = 0.9));
    check_row!(35, fraction_interval_wilson, array, (k: count = 3, n: count = 10, cl: real = 0.9));
    check_row!(36, onoff_p_bi, real, (n_on: count = 10, n_off: count = 5, tau: real = 2.0));
    check_row!(37, onoff_z_bi, real, (n_on: count = 10, n_off: count = 5, tau: real = 2.0));
    check_row!(38, fc_gauss_acceptance, array, (m: real = 1.0, cl: real = 0.9));
    check_row!(39, fc_gauss_interval, array, (x: real = 1.0, cl: real = 0.9));
    check_row!(40, fc_gauss_interval_sigma, array, (x: real = 2.0, sigma: real = 2.0, cl: real = 0.9));
    #[test]
    fn count_ratio_calls() {
        let mut out = vec![];
        // Exact with b = 0: no upper limit, flag 0 and NaN, never a plain number.
        call::<f64>(45, &[5.0, 0.0, 1.0, 1.0, 0.9, 0.0, 0.5, 0.5], &mut out).unwrap();
        assert_eq!(out.len(), 3);
        assert!(out[0] > 0.0 && out[1].is_nan() && out[2].to_bits() == 0.0_f64.to_bits());
        call::<f64>(45, &[5.0, 2.0, 1.0, 1.0, 0.9, 2.0, 0.5, 0.5], &mut out).unwrap();
        assert!(out[1].is_finite() && out[2].to_bits() == 1.0_f64.to_bits());
        call::<f64>(46, &[5.0, 0.0, 1.0, 1.0, 0.9, 1.0, 0.5, 0.5], &mut out).unwrap();
        assert_eq!(out.len(), 2);
        assert_eq!(out[1].to_bits(), 1.0_f64.to_bits());
        // A bad method, a wrong count of arguments and a bad input.
        assert!(matches!(call::<f64>(45, &[5.0, 2.0, 1.0, 1.0, 0.9, 3.0, 0.5, 0.5], &mut out), Err(Fault::BadCall(_))));
        assert!(matches!(call::<f64>(46, &[5.0, 2.0], &mut out), Err(Fault::BadCall(_))));
        assert!(matches!(call::<f64>(45, &[5.0, 2.0, 0.0, 1.0, 0.9, 0.0, 0.5, 0.5], &mut out), Err(Fault::Core(_))));
    }
    #[test]
    fn measured_calls() {
        // Exact inputs reproduce the plain bits with zero deviation and the full gradient.
        let mut out = vec![];
        let mut reasons = vec![];
        call_u::<f64>(16, &[3.0, 2.3, 0.0], &mut out, &mut reasons).unwrap();
        let plain = stats::poisson_pmf::<f64>(3, 2.3).unwrap();
        assert_eq!(out.len(), 4);
        assert_eq!(out[0].to_bits(), plain.to_bits());
        assert_eq!(out[1].to_bits(), 0.0_f64.to_bits());
        assert!(out[3].is_finite() && out[3].abs() > 0.0);
        // A deviation gives variance g^2 s^2.
        call_u::<f64>(16, &[3.0, 2.3, 0.1], &mut out, &mut reasons).unwrap();
        assert!((out[1] - out[3].abs() * 0.1).abs() < 1e-12);
        for bad in [-1.0, f64::NAN, f64::INFINITY] {
            let e = call_u::<f64>(16, &[3.0, 2.3, bad], &mut out, &mut reasons);
            assert!(matches!(e, Err(Fault::Uncertain(c, "std_dev", _)) if c == 6 + 256 * 2));
            assert_eq!(out.len(), 0);
        }
    }
    #[test]
    fn measured_call_errors() {
        let mut out = vec![];
        let mut reasons = vec![];
        assert!(matches!(
            call_u::<f64>(16, &[3.5, 2.3, 0.0], &mut out, &mut reasons),
            Err(Fault::BadCall(_))
        ));
        assert!(matches!(
            call_u::<f64>(16, &[3.0, 2.3], &mut out, &mut reasons),
            Err(Fault::BadCall(_))
        ));
        assert!(matches!(
            call_u::<f64>(16, &[3.0, f64::NAN, 0.0], &mut out, &mut reasons),
            Err(Fault::Core(_))
        ));
    }
    #[test]
    fn measured_call_shapes() {
        let mut out = vec![];
        let mut reasons = vec![];
        // Multi-output call: three outputs, each with value, deviation, note and two gradients.
        call_u::<f64>(19, &[3.0, 1.1, 0.1, 2.2, 0.2], &mut out, &mut reasons).unwrap();
        assert_eq!((out.len(), reasons.len()), (3 * 5, 3));
        // No measured form for the integer outputs.
        for f in [24, 25, 36] {
            assert!(matches!(
                call_u::<f64>(f, &[], &mut out, &mut reasons),
                Err(Fault::BadCall(_))
            ));
        }
        STATE.with(|s| s.borrow_mut().args = vec![3.0, 2.3, 0.1]);
        assert_eq!(rm_physstats_wasm_call_u(16), 0);
        assert_eq!(rm_physstats_wasm_result_len(), 4);
        STATE.with(|s| s.borrow_mut().args = vec![3.0, 2.3, -0.1]);
        assert_eq!(rm_physstats_wasm_call_u_f32(16), 6 + 256 * 2);
    }
    #[test]
    fn names_and_unknown_calls() {
        let exports = include_str!("../../capi/src/lib.rs");
        let names: Vec<_> = exports
            .lines()
            .filter(|l| l.trim_start().starts_with("export!("))
            .map(|l| {
                let (_, rest) = l.split_once(", rm_physstats_").unwrap();
                rest.split(',').next().unwrap()
            })
            .collect();
        assert_eq!(FUNCTION_NAMES.len(), names.len() + 6);
        for (actual, expected) in FUNCTION_NAMES.iter().zip(names) {
            assert_eq!(actual.to_str().unwrap(), expected);
        }
        for f in [47, u32::MAX] {
            assert_eq!(run::<f64>(f), 100);
            assert_eq!(rm_physstats_wasm_result_len(), 0);
        }
        assert_eq!(rm_physstats_wasm_args(16_777_217), 0);
        assert_eq!(STATE.with(|s| s.borrow().detail.code), 100);
    }
}
