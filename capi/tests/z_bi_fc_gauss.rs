//! Replays tests/data/z_bi_fc_gauss.tsv through the C exports of the on/off binomial significance and the
//! Gaussian Feldman-Cousins interval, with the tolerances of tests/z_bi_fc_gauss.rs, and tests invalid input.
#![cfg(test)]

use ricemath_phys_stats_capi as capi;

const ROWS: &str = include_str!("../../tests/data/z_bi_fc_gauss.tsv");

fn rows(kind: &str) -> Vec<(Vec<f64>, Vec<f64>)> {
    ROWS.lines()
        .filter(|l| !l.starts_with('#') && l.split('\t').next() == Some(kind))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let parse = |s: &str, sep: char| s.split(sep).map(|v| v.parse().unwrap()).collect();
            (parse(f[1], '|'), parse(f[2], ' '))
        })
        .collect()
}
fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(f64::MIN_POSITIVE)
}

#[test]
fn onoff_exports_match_the_reference() {
    for (a, v) in rows("zbi") {
        let (n_on, n_off, tau) = (a[0] as u32, a[1] as u32, a[2]);
        let (mut p, mut z) = (0.0_f64, 0.0_f64);
        // SAFETY: live outputs; detail may be null.
        unsafe {
            assert_eq!(
                capi::rm_physstats_onoff_p_bi(n_on, n_off, tau, &raw mut p, core::ptr::null_mut()),
                0
            );
        }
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
        unsafe {
            assert_eq!(
                capi::rm_physstats_onoff_p_bi_f32(
                    n_on,
                    n_off,
                    tau as f32,
                    &raw mut p32,
                    core::ptr::null_mut()
                ),
                0
            );
            if n_on > 0 {
                let c = capi::rm_physstats_onoff_z_bi_f32(
                    n_on,
                    n_off,
                    tau as f32,
                    &raw mut z32,
                    core::ptr::null_mut(),
                );
                assert!(c == 0 || p32 < 1e-30, "{a:?}");
            }
        }
    }
}

#[test]
fn fc_gauss_exports_match_the_reference() {
    for (a, v) in rows("fcacc") {
        let mut out = [0.0_f64; 2];
        // SAFETY: live outputs; detail may be null.
        let code = unsafe {
            capi::rm_physstats_fc_gauss_acceptance(a[0], a[1], &raw mut out, core::ptr::null_mut())
        };
        assert_eq!(code, 0);
        for i in 0..2 {
            assert!((out[i] - v[i]).abs() < 1e-10 * v[i].abs().max(1.0), "{a:?}");
        }
        let mut o32 = [0.0_f32; 2];
        // SAFETY: as above.
        assert_eq!(
            // SAFETY: live outputs or null detail, as above.
            unsafe {
                capi::rm_physstats_fc_gauss_acceptance_f32(
                    a[0] as f32,
                    a[1] as f32,
                    &raw mut o32,
                    core::ptr::null_mut(),
                )
            },
            0
        );
    }
    for (a, v) in rows("fcint") {
        let mut out = [0.0_f64; 2];
        // SAFETY: as above.
        let code = unsafe {
            capi::rm_physstats_fc_gauss_interval(a[0], a[1], &raw mut out, core::ptr::null_mut())
        };
        assert_eq!(code, 0);
        for i in 0..2 {
            assert!((out[i] - v[i]).abs() < 1e-10 * v[i].abs().max(1.0), "{a:?}");
        }
        let mut scaled = [0.0_f64; 2];
        // SAFETY: as above.
        assert_eq!(
            // SAFETY: live outputs or null detail, as above.
            unsafe {
                capi::rm_physstats_fc_gauss_interval_sigma(
                    a[0] * 2.0,
                    2.0,
                    a[1],
                    &raw mut scaled,
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for i in 0..2 {
            assert!((scaled[i] - 2.0 * out[i]).abs() < 1e-9 * out[i].abs().max(1.0));
        }
        let mut o32 = [0.0_f32; 2];
        // SAFETY: as above.
        unsafe {
            assert_eq!(
                capi::rm_physstats_fc_gauss_interval_f32(
                    a[0] as f32,
                    a[1] as f32,
                    &raw mut o32,
                    core::ptr::null_mut()
                ),
                0
            );
            assert_eq!(
                capi::rm_physstats_fc_gauss_interval_sigma_f32(
                    a[0] as f32,
                    1.0,
                    a[1] as f32,
                    &raw mut o32,
                    core::ptr::null_mut()
                ),
                0
            );
        }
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
