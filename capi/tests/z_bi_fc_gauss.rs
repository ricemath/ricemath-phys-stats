//! Replays `tests/data/z_bi_fc_gauss.tsv` through the C exports of the on/off binomial significance and the
//! Gaussian Feldman-Cousins interval, with the tolerances of `tests/z_bi_fc_gauss.rs`, and tests invalid input.
#![cfg(test)]

use ricemath_phys_stats_capi as capi;

const ROWS: &str = include_str!("../../tests/data/z_bi_fc_gauss.tsv");

/// Argument fields stay text so each call parses the type it needs; values are `f64`.
fn rows(kind: &str) -> Vec<(Vec<&'static str>, Vec<f64>)> {
    ROWS.lines()
        .filter(|l| !l.starts_with('#') && l.split('\t').next() == Some(kind))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let v = f[2].split(' ').map(|x| x.parse().unwrap()).collect();
            (f[1].split('|').collect(), v)
        })
        .collect()
}
fn d(s: &str) -> f64 {
    s.parse().unwrap()
}
fn s(x: &str) -> f32 {
    x.parse().unwrap()
}
fn n(x: &str) -> u32 {
    x.parse().unwrap()
}
fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(f64::MIN_POSITIVE)
}

#[test]
fn onoff_exports_match_the_reference() {
    for (a, v) in rows("zbi") {
        let (n_on, n_off, tau) = (n(a[0]), n(a[1]), d(a[2]));
        let (mut p, mut z) = (0.0_f64, 0.0_f64);
        // SAFETY: live outputs; detail may be null.
        let code_p = unsafe {
            capi::rm_physstats_onoff_p_bi(n_on, n_off, tau, &raw mut p, core::ptr::null_mut())
        };
        assert_eq!(code_p, 0);
        assert!(rel(p, v[0]) < 1e-11 || (p - v[0]).abs() == 0.0, "{a:?}");
        // SAFETY: as above.
        let code = unsafe {
            capi::rm_physstats_onoff_z_bi(n_on, n_off, tau, &raw mut z, core::ptr::null_mut())
        };
        if n_on == 0 {
            assert_ne!(code, 0);
        } else {
            assert_eq!(code, 0);
            assert!((z - v[1]).abs() < 1e-11 * v[1].abs().max(1.0), "{a:?}");
        }
        if n_on + n_off > 60 {
            continue;
        }
        let (mut p32, mut z32) = (0.0_f32, 0.0_f32);
        // SAFETY: as above.
        let code32 = unsafe {
            capi::rm_physstats_onoff_p_bi_f32(
                n_on,
                n_off,
                s(a[2]),
                &raw mut p32,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code32, 0);
        if n_on > 0 {
            // SAFETY: as above.
            let c = unsafe {
                capi::rm_physstats_onoff_z_bi_f32(
                    n_on,
                    n_off,
                    s(a[2]),
                    &raw mut z32,
                    core::ptr::null_mut(),
                )
            };
            assert!(c == 0 || p32 < 1e-30, "{a:?}");
        }
    }
}

#[test]
fn fc_gauss_exports_match_the_reference() {
    for (a, v) in rows("fcacc") {
        let mut out = [0.0_f64; 2];
        // SAFETY: live outputs; detail may be null.
        let code = unsafe {
            capi::rm_physstats_fc_gauss_acceptance(
                d(a[0]),
                d(a[1]),
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        for i in 0..2 {
            assert!((out[i] - v[i]).abs() < 1e-10 * v[i].abs().max(1.0), "{a:?}");
        }
        let mut o32 = [0.0_f32; 2];
        // SAFETY: as above.
        let code32 = unsafe {
            capi::rm_physstats_fc_gauss_acceptance_f32(
                s(a[0]),
                s(a[1]),
                &raw mut o32,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code32, 0);
    }
    for (a, v) in rows("fcint") {
        let (x, cl) = (d(a[0]), d(a[1]));
        let mut out = [0.0_f64; 2];
        // SAFETY: as above.
        let code = unsafe {
            capi::rm_physstats_fc_gauss_interval(x, cl, &raw mut out, core::ptr::null_mut())
        };
        assert_eq!(code, 0);
        for i in 0..2 {
            assert!((out[i] - v[i]).abs() < 1e-10 * v[i].abs().max(1.0), "{a:?}");
        }
        let mut scaled = [0.0_f64; 2];
        // SAFETY: as above.
        let code_sigma = unsafe {
            capi::rm_physstats_fc_gauss_interval_sigma(
                x * 2.0,
                2.0,
                cl,
                &raw mut scaled,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code_sigma, 0);
        for i in 0..2 {
            assert!((scaled[i] - 2.0 * out[i]).abs() < 1e-9 * out[i].abs().max(1.0));
        }
        let mut o32 = [0.0_f32; 2];
        // SAFETY: as above.
        let code32 = unsafe {
            capi::rm_physstats_fc_gauss_interval_f32(
                s(a[0]),
                s(a[1]),
                &raw mut o32,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code32, 0);
        // SAFETY: as above.
        let code32s = unsafe {
            capi::rm_physstats_fc_gauss_interval_sigma_f32(
                s(a[0]),
                1.0,
                s(a[1]),
                &raw mut o32,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code32s, 0);
    }
}

#[test]
fn invalid_input_gives_a_code_and_detail() {
    let mut p = -17.0_f64;
    let mut detail = capi::RmPhysstatsErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: live outputs.
    let code = unsafe { capi::rm_physstats_onoff_p_bi(3, 3, 0.0, &raw mut p, &raw mut detail) };
    assert_eq!(code, 769);
    assert_eq!(p, -17.0);
    assert_eq!(detail.code, 769);
    let mut out = [-17.0_f64; 2];
    // SAFETY: as above.
    assert_eq!(
        // SAFETY: live outputs or null detail, as above.
        unsafe {
            capi::rm_physstats_fc_gauss_interval(1.0, 2.0, &raw mut out, core::ptr::null_mut())
        },
        513
    );
    // SAFETY: as above.
    assert_ne!(
        // SAFETY: live outputs or null detail, as above.
        unsafe {
            capi::rm_physstats_fc_gauss_interval_sigma(
                1.0,
                0.0,
                0.9,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        0
    );
    // SAFETY: as above.
    assert_ne!(
        // SAFETY: live outputs or null detail, as above.
        unsafe {
            capi::rm_physstats_fc_gauss_acceptance(-1.0, 0.9, &raw mut out, core::ptr::null_mut())
        },
        0
    );
    // SAFETY: a null required output is an error, not a crash.
    assert_ne!(
        // SAFETY: live outputs or null detail, as above.
        unsafe {
            capi::rm_physstats_onoff_z_bi(3, 3, 1.0, core::ptr::null_mut(), core::ptr::null_mut())
        },
        0
    );
}
