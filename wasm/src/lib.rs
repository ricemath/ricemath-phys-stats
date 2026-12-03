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
        pub const FUNCTION_NAMES: [&CStr; 30] = [$({
            const NAME: &str = concat!(stringify!($name), "\0");
            match CStr::from_bytes_with_nul(NAME.as_bytes()) { Ok(n) => n, Err(_) => c"" }
        }),+];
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
                _ => Err(Fault::BadCall("unknown function number")),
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
    detail: RmPhysstatsErrorDetail,
}
std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: zero_detail() });
}
fn failure(fault: Fault) -> RmPhysstatsErrorDetail {
    match fault {
        Fault::Core(f) => f.detail(),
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
        } = &mut *s;
        *detail = call::<T>(function, args, result).map_or_else(failure, |()| zero_detail());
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
    rm_physstats_wasm_result_ptr() -> u32, "Address of the f64 result list.", STATE.with(|s| address(s.borrow().result.as_ptr()));
    rm_physstats_wasm_result_len() -> u32, "Number of f64 results.", STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0));
    rm_physstats_wasm_error_ptr() -> u32, "Address of the C error detail record.", STATE.with(|s| address(&raw const s.borrow().detail));
    rm_physstats_wasm_function_count() -> u32, "Number of numbered core functions.", 30;
    rm_physstats_wasm_function_name(function: u32) -> u32, "Static C name address, or zero for an unknown number.", {
        usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i)).map_or(0, |n| address(n.as_ptr()))
    };
    rm_physstats_wasm_status_name(status: i32) -> u32, "Static C status name address.", {
        if status == RM_PHYSSTATS_WASM_BAD_CALL { address(c"bad_call".as_ptr()) }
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
                    let args = [$(wire!($kind, $value)),+];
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
    macro_rules! wire {
        (real, $v:expr) => {
            $v
        };
        (count, $v:expr) => {
            f64::from($v)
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
    #[test]
    fn names_and_unknown_calls() {
        let exports = include_str!("../../capi/src/lib.rs");
        let names: Vec<_> = exports
            .lines()
            .filter(|l| l.starts_with("export!("))
            .map(|l| {
                l.split(", rm_physstats_")
                    .nth(1)
                    .unwrap()
                    .split(',')
                    .next()
                    .unwrap()
            })
            .collect();
        assert_eq!(FUNCTION_NAMES.len(), names.len());
        for (actual, expected) in FUNCTION_NAMES.iter().zip(names) {
            assert_eq!(actual.to_str().unwrap(), expected);
        }
        for f in [30, u32::MAX] {
            assert_eq!(run::<f64>(f), 100);
            assert_eq!(rm_physstats_wasm_result_len(), 0);
        }
        assert_eq!(rm_physstats_wasm_args(16_777_217), 0);
        assert_eq!(STATE.with(|s| s.borrow().detail.code), 100);
    }
    #[test]
    fn count_representation_and_capacity() {
        for n in [-1.0, 0.5, f64::NAN, f64::INFINITY, 4_294_967_296.0] {
            let mut out = vec![99.0];
            assert!(matches!(
                call::<f32>(16, &[n, 2.0], &mut out),
                Err(Fault::BadCall(_))
            ));
            assert!(out.is_empty());
        }
        assert_eq!(count(-0.0).unwrap(), 0);
        assert_eq!(count(f64::from(u32::MAX)).unwrap(), u32::MAX);
        let mut out = vec![99.0];
        assert!(matches!(
            call::<f64>(3, &vec![0.0; MAX_VALUES + 1], &mut out),
            Err(Fault::BadCall(_))
        ));
        assert!(out.is_empty());
        assert_eq!(rm_physstats_wasm_function_count(), 30);
        assert_eq!(rm_physstats_wasm_function_name(30), 0);
        assert_eq!(
            rm_physstats_wasm_status_name(100),
            address(c"bad_call".as_ptr())
        );
        assert_eq!(
            rm_physstats_wasm_version(),
            address(capi::rm_physstats_version())
        );
    }
}
