//! Given the shared uncertainty support of the C library, when propagation, seam
//! classification, validation and output handling run, then they follow the ABI rules.
#![cfg(test)]

use core::ffi::CStr;
use ricemath_phys_stats_capi::uncertain::*;

fn text(note: i32) -> String {
    // SAFETY: the function returns a static zero-terminated string.
    unsafe { CStr::from_ptr(rm_phys_stats_note_text(note)) }
        .to_string_lossy()
        .into_owned()
}

#[test]
fn notes_decode() {
    assert_eq!(text(0), "no warning");
    for pos in 0..10_usize {
        let near = text(encode_note(NOTE_NEAR_LIMIT, Some(pos)));
        let unav = text(encode_note(NOTE_UNAVAILABLE, Some(pos)));
        assert!(near.starts_with("near_limit"), "{near}");
        assert!(unav.starts_with("unavailable"), "{unav}");
        if pos < 8 {
            assert!(near.ends_with(&format!(
                "input {} is within two standard deviations of a limit",
                pos + 1
            )));
            assert!(unav.ends_with(&format!("input {}", pos + 1)));
        }
    }
    assert_eq!(encode_note(NOTE_NEAR_LIMIT, Some(2)), 1 + 256 * 3);
    assert_eq!(encode_note(NOTE_UNAVAILABLE, None), 2);
    assert_eq!(text(7), "unknown note");
    assert_eq!(text(-1), "unknown note");
}

#[test]
fn layout_is_frozen() {
    use core::mem::{offset_of, size_of};
    assert_eq!(size_of::<RmPhysStatsMeasured>(), 16);
    assert_eq!(size_of::<RmPhysStatsMeasuredF32>(), 8);
    assert_eq!(size_of::<RmPhysStatsMeasuredOut>(), 24);
    assert_eq!(size_of::<RmPhysStatsMeasuredOutF32>(), 12);
    assert_eq!(offset_of!(RmPhysStatsMeasuredOut, note), 16);
    assert_eq!(offset_of!(RmPhysStatsMeasuredOutF32, note), 8);
}

#[test]
fn propagation_is_the_full_sum() {
    let g = [2.0, -1.0, 0.5];
    let u = [0.5, 2.0, 4.0];
    let mut r = [[1.0, 0.3, -0.2], [0.3, 1.0, 0.1], [-0.2, 0.1, 1.0]];
    assert!(check_correlation(&r, 4).is_ok());
    let a: Vec<f64> = g.iter().zip(&u).map(|(g, u)| g * u).collect();
    let mut var = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            var += a[i] * a[j] * r[i][j];
        }
    }
    let p = propagate(g, &u, Some(&r));
    assert!((p.std_dev - var.sqrt()).abs() < 1e-12);
    assert_eq!(p.gradient, g);
    let ind = propagate(g, &u, None);
    let want = (a.iter().map(|x| x * x).sum::<f64>()).sqrt();
    assert!((ind.std_dev - want).abs() < 1e-12);
    r[0][0] = 1.0;
    // Exact inputs keep derivatives; all exact gives zero.
    let ex = propagate(g, &[0.0; 3], Some(&r));
    assert_eq!(ex.std_dev, 0.0);
    assert_eq!(ex.gradient, g);
    let one = propagate(g, &[0.5, 0.0, 0.0], None);
    assert!((one.std_dev - 1.0).abs() < 1e-12);
}

#[test]
fn bad_inputs_are_named() {
    let e = check_std_devs(&[1.0, -1.0], &["a", "b"]).unwrap_err();
    assert_eq!(e.detail().code, RM_PHYS_STATS_BAD_STD_DEV + 256 * 2);
    assert!(check_std_devs(&[f64::NAN], &["a"]).is_err());
    assert!(check_std_devs(&[f64::INFINITY], &["a"]).is_err());
    assert!(check_std_devs(&[0.0, 2.0], &["a", "b"]).is_ok());
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert_eq!(
        check_correlation(&bad, 3).unwrap_err().detail().code,
        RM_PHYS_STATS_BAD_CORRELATION + 768
    );
    let not_psd = [[1.0, 2.0], [2.0, 1.0]];
    assert!(check_correlation(&not_psd, 3).is_err());
    let diag = [[2.0, 0.0], [0.0, 1.0]];
    assert!(check_correlation(&diag, 3).is_err());
    let e = check_nominal(-1.0, 0.0, 1.0, "p", 2).unwrap_err();
    assert_eq!(e.detail().code, 1 + 512);
    assert!(check_nominal(f64::NAN, 0.0, 1.0, "p", 2).is_err());
    let e = check_pointers(&[(false, "a"), (true, "out")]).unwrap_err();
    assert_eq!(e.detail().code, 3 + 512);
    assert!(
        [
            RM_PHYS_STATS_BAD_STD_DEV,
            RM_PHYS_STATS_BAD_CORRELATION,
            RM_PHYS_STATS_UNAVAILABLE
        ]
        .iter()
        .all(|n| *n > 5)
    );
}

#[test]
fn corners_and_jumps() {
    let u = [1.0, 0.0];
    let side = |value, g0| Side {
        value,
        gradient: [g0, 1.0],
    };
    // Corner: step 0.005 <= 0.01 * 2 -> near_limit with u + s.
    match classify_seam(&[side(1.0, 2.0), side(1.005, 1.0)], &u, None) {
        Seam::Near {
            std_dev,
            gradient,
            step,
        } => {
            assert!((step - 0.005).abs() < 1e-12);
            assert!((std_dev - 2.005).abs() < 1e-12);
            assert!((std_dev_of(&gradient, &u, None) - std_dev).abs() < 1e-12);
        }
        other => panic!("{other:?}"),
    }
    // A larger step is a jump.
    assert_eq!(
        classify_seam(&[side(1.0, 2.0), side(1.5, 1.0)], &u, None),
        Seam::Jump
    );
    // Zero uncertainty is safe.
    let zero = [0.0, 0.0];
    match classify_seam(&[side(1.0, 2.0), side(1.0, 1.0)], &zero, None) {
        Seam::Near { std_dev, step, .. } => assert_eq!((std_dev, step), (0.0, 0.0)),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        classify_seam(&[side(1.0, 2.0), side(1.1, 1.0)], &zero, None),
        Seam::Jump
    );
    assert_eq!(classify_seam(&[side(1.0, 2.0)], &u, None), Seam::Clear);
    assert!(near_seam(1.9, 1.0) && !near_seam(2.1, 1.0));
}

#[test]
fn outputs_are_marked_or_fail() {
    let ok = Item {
        value: 1.0,
        std_dev: 0.1,
        note: encode_note(NOTE_NEAR_LIMIT, Some(0)),
    };
    let items = resolve([Slot::Ready(ok), Slot::Lost(Some(1))]).unwrap();
    assert_eq!(items[0], ok);
    assert!(items[1].value.is_nan() && items[1].std_dev.is_nan());
    assert_eq!(items[1].note, 2 + 256 * 2);
    let nan = Item {
        value: f64::NAN,
        ..ok
    };
    assert_eq!(
        resolve([Slot::Ready(ok), Slot::Ready(nan)]).unwrap()[1].note & 255,
        2
    );
    let e = resolve([Slot::Lost(None), Slot::Ready(nan)]).unwrap_err();
    assert_eq!(e.detail().code & 255, RM_PHYS_STATS_UNAVAILABLE);
    let o = out_f32(ok);
    assert_eq!((o.value, o.note), (1.0, ok.note));
    assert_eq!(out_f64(ok).reserved, 0);
    assert_eq!(
        in_f32(RmPhysStatsMeasuredF32 {
            value: 0.5,
            std_dev: 0.25
        }),
        (0.5, 0.25)
    );
}
