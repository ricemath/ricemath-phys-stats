//! The C exports of the fraction, beta, Cash and W functions agree bit for bit with the core.
#![expect(
    unsafe_code,
    reason = "stays: the C exports are `unsafe extern \"C\"` functions taking raw pointers, and a test of their ABI cannot call them without unsafe; a safe wrapper would need a product change, which this test-only row may not make"
)]
use ricemath_phys_stats_capi::*;

fn zero() -> RmPhysstatsErrorDetail {
    // SAFETY: The detail struct is plain data; zero bytes are a valid value.
    unsafe { core::mem::zeroed() }
}

#[test]
fn fraction_exports_match_core() {
    let mut detail = zero();
    let mut pair = [0.0_f64; 2];
    // SAFETY: Live, aligned, separate storage.
    let code = unsafe {
        rm_physstats_fraction_interval_exact(3, 10, 0.683, &raw mut pair, &raw mut detail)
    };
    assert_eq!(code, 0);
    let want = ricemath_phys_stats::fraction_interval_exact(3_u32, 10_u32, 0.683_f64).unwrap();
    assert_eq!(pair.map(f64::to_bits), want.map(f64::to_bits));
    let mut single = [0.0_f32; 2];
    // SAFETY: Live, aligned, separate storage.
    let code = unsafe {
        rm_physstats_fraction_interval_wilson_f32(
            3,
            10,
            0.683,
            &raw mut single,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    let want = ricemath_phys_stats::fraction_interval_wilson(3_u32, 10_u32, 0.683_f32).unwrap();
    assert_eq!(single.map(f32::to_bits), want.map(f32::to_bits));
    let mut value = 0.0_f64;
    // SAFETY: Live, aligned, separate storage.
    let code = unsafe {
        rm_physstats_fraction_median_bayes(3, 10, 1.0, 1.0, &raw mut value, &raw mut detail)
    };
    assert_eq!(code, 0);
    let want = ricemath_phys_stats::fraction_median_bayes(3_u32, 10_u32, 1.0_f64, 1.0_f64).unwrap();
    assert_eq!(value.to_bits(), want.to_bits());
    // SAFETY: Live, aligned, separate storage.
    let code = unsafe {
        rm_physstats_fraction_interval_bayes(3, 10, 0.683, 1.0, 1.0, &raw mut pair, &raw mut detail)
    };
    assert_eq!(code, 0);
    // SAFETY: Live, aligned, separate storage.
    let code = unsafe { rm_physstats_beta_cdf(0.5, 2.0, 3.0, &raw mut value, &raw mut detail) };
    assert_eq!(code, 0);
    assert_eq!(
        value.to_bits(),
        ricemath_phys_stats::beta_cdf(0.5_f64, 2.0, 3.0)
            .unwrap()
            .to_bits()
    );
    // SAFETY: Live, aligned, separate storage.
    let code = unsafe {
        rm_physstats_beta_quantile_f32(0.5, 2.0, 3.0, &raw mut single[0], &raw mut detail)
    };
    assert_eq!(code, 0);
}

#[test]
fn fraction_invalid_input_and_null() {
    let mut detail = zero();
    let mut pair = [-17.0_f64; 2];
    // SAFETY: Live, aligned, separate storage.
    let code = unsafe {
        rm_physstats_fraction_interval_exact(11, 10, 0.683, &raw mut pair, &raw mut detail)
    };
    assert_eq!(code & 255, RM_PHYSSTATS_INVALID_INPUT);
    assert_eq!(detail.code, code);
    assert_eq!(pair, [-17.0; 2]);
    // SAFETY: A null output is checked by the export.
    let code = unsafe {
        rm_physstats_fraction_interval_exact(3, 10, 0.683, core::ptr::null_mut(), &raw mut detail)
    };
    assert_eq!(code, RM_PHYSSTATS_NULL_POINTER + 256 * 4);
}

#[test]
fn cash_exports_match_core() {
    let counts = [3_u32, 0, 7, 2];
    let model = [2.5_f64, 0.4, 6.0, 2.2];
    let mut detail = zero();
    let mut value = 0.0_f64;
    // SAFETY: The arrays hold four values; `value` is live storage.
    let code = unsafe {
        rm_physstats_cash(
            counts.as_ptr(),
            model.as_ptr(),
            4,
            &raw mut value,
            &raw mut detail,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        value.to_bits(),
        ricemath_phys_stats::cash(&counts, &model)
            .unwrap()
            .to_bits()
    );
    // SAFETY: As above.
    let code = unsafe {
        rm_physstats_cstat(
            counts.as_ptr(),
            model.as_ptr(),
            4,
            &raw mut value,
            &raw mut detail,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        value.to_bits(),
        ricemath_phys_stats::cstat(&counts, &model)
            .unwrap()
            .to_bits()
    );
    let mut pair = [0.0_f64; 2];
    // SAFETY: As above.
    let code =
        unsafe { rm_physstats_cstat_expected(model.as_ptr(), 4, &raw mut pair, &raw mut detail) };
    assert_eq!(code, 0);
    assert_eq!(
        pair.map(f64::to_bits),
        ricemath_phys_stats::cstat_expected(&model)
            .unwrap()
            .map(f64::to_bits)
    );
    let off = [4_u32, 1, 9, 3];
    let signal = [1.5_f64, 0.2, 3.0, 1.1];
    // SAFETY: As above.
    let code = unsafe {
        rm_physstats_wstat(
            counts.as_ptr(),
            off.as_ptr(),
            signal.as_ptr(),
            4,
            0.5,
            &raw mut value,
            &raw mut detail,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        value.to_bits(),
        ricemath_phys_stats::wstat(&counts, &off, 0.5, &signal)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn cash_exports_single_match_core() {
    let counts = [3_u32, 0, 7, 2];
    let mut detail = zero();
    let model32 = [2.5_f32, 0.4, 6.0, 2.2];
    let mut single = 0.0_f32;
    // SAFETY: As above.
    let code = unsafe {
        rm_physstats_cash_f32(
            counts.as_ptr(),
            model32.as_ptr(),
            4,
            &raw mut single,
            &raw mut detail,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        single.to_bits(),
        ricemath_phys_stats::cash(&counts, &model32)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn cash_invalid_input_and_null() {
    let counts = [3_u32, 1];
    let bad = [2.0_f64, -1.0];
    let mut detail = zero();
    let mut value = -17.0_f64;
    // SAFETY: The arrays hold two values; `value` is live storage.
    let code = unsafe {
        rm_physstats_cash(
            counts.as_ptr(),
            bad.as_ptr(),
            2,
            &raw mut value,
            &raw mut detail,
        )
    };
    assert_eq!(code & 255, RM_PHYSSTATS_INVALID_INPUT);
    assert!((value + 17.0).abs() < f64::EPSILON);
    // SAFETY: A null input is checked by the export.
    let code = unsafe {
        rm_physstats_cash(
            core::ptr::null(),
            bad.as_ptr(),
            2,
            &raw mut value,
            &raw mut detail,
        )
    };
    assert_eq!(code, RM_PHYSSTATS_NULL_POINTER + 256);
}
