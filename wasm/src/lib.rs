//! Numbered WebAssembly calls for physics counting statistics.
#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! check_row {
        ($id:literal, $name:ident, $shape:ident, ($($p:ident: $kind:ident = $value:expr),+)) => {
            #[test]
            fn $name() {
                fn check<T: Float>() {
                    $(let $p = input!($kind, $value, T);)+
                    let expected = stats::$name($($p),+).unwrap();
                    let expected = output!($shape, expected);
                    let args = [$(wire!($kind, $value)),+];
                    let mut out = vec![99.0];
                    call::<T>($id, &args, &mut out).unwrap();
                    assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
                    STATE.with(|s| s.borrow_mut().args = args.to_vec());
                    assert_eq!(run::<T>($id), 0);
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
    macro_rules! wire {
        (real, $v:expr) => { $v };
        (count, $v:expr) => { f64::from($v) };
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
        let names: Vec<_> = exports.lines().filter(|l| l.starts_with("export!(")).map(|l| l.split(", rm_physstats_").nth(1).unwrap().split(',').next().unwrap()).collect();
        assert_eq!(FUNCTION_NAMES.len(), names.len());
        for (actual, expected) in FUNCTION_NAMES.iter().zip(names) { assert_eq!(actual.to_str().unwrap(), expected); }
        for f in [30, u32::MAX] { assert_eq!(run::<f64>(f), 100); assert_eq!(rm_physstats_wasm_result_len(), 0); }
        assert_eq!(rm_physstats_wasm_args(16_777_217), 0);
        assert_eq!(STATE.with(|s| s.borrow().detail.code), 100);
    }
}
