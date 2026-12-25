//! The C exports of the count ratio and the hardness ratio: oracle replay and absent limits.
#![expect(unsafe_code, reason = "the test calls the C exports")]
use ricemath_phys_stats_capi::*;

fn zero() -> RmPhysstatsErrorDetail {
    // SAFETY: The detail struct is plain data; zero bytes are a valid value.
    unsafe { core::mem::zeroed() }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 + 1e-9 * b.abs()
}

#[test]
fn replay_oracle_rows_through_c() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tests/data/count_ratio.tsv"
    ))
    .unwrap();
    let mut seen = 0;
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = l.split('\t').collect();
        let a: Vec<&str> = f[1].split('|').collect();
        let v: Vec<&str> = f[2].split(' ').collect();
        let (na, nb): (u32, u32) = (a[0].parse().unwrap(), a[1].parse().unwrap());
        let (ea, eb, cl): (f64, f64, f64) = (
            a[2].parse().unwrap(),
            a[3].parse().unwrap(),
            a[4].parse().unwrap(),
        );
        let (m, pa, pb) = match a[5] {
            "exact" => (0, 1.0, 1.0),
            "wilson" => (1, 1.0, 1.0),
            _ => (2, a[6].parse().unwrap(), a[7].parse().unwrap()),
        };
        let mut out = [7.0_f64; 2];
        let mut detail = zero();
        let code = if f[0] == "ratio" {
            // SAFETY: Live, aligned, separate storage.
            unsafe {
                rm_physstats_count_ratio_interval(
                    na,
                    nb,
                    ea,
                    eb,
                    cl,
                    m,
                    pa,
                    pb,
                    &raw mut out,
                    &raw mut detail,
                )
            }
        } else {
            // SAFETY: Live, aligned, separate storage.
            unsafe {
                rm_physstats_hardness_ratio_interval(
                    na,
                    nb,
                    ea,
                    eb,
                    cl,
                    m,
                    pa,
                    pb,
                    &raw mut out,
                    &raw mut detail,
                )
            }
        };
        assert!(close(out[0], v[0].parse().unwrap()), "{l} lo {}", out[0]);
        if v[1] == "none" {
            assert_eq!(code, RM_PHYSSTATS_ABSENT_LIMIT, "{l}");
            assert!(out[1].is_nan(), "{l}");
        } else {
            assert_eq!(code, RM_PHYSSTATS_OK, "{l}");
            assert!(
                out[1].is_finite() && close(out[1], v[1].parse().unwrap()),
                "{l} hi"
            );
        }
        seen += 1;
    }
    assert!(seen >= 40);
}

#[test]
fn absent_limit_is_nan_and_never_zero() {
    let mut out = [7.0_f64; 2];
    let mut detail = zero();
    // SAFETY: Live, aligned, separate storage.
    let code = unsafe {
        rm_physstats_count_ratio_interval(
            5,
            0,
            1.0,
            1.0,
            0.9,
            0,
            1.0,
            1.0,
            &raw mut out,
            &raw mut detail,
        )
    };
    assert_eq!(code & 255, RM_PHYSSTATS_ABSENT_LIMIT);
    assert_eq!(detail.code, code);
    assert!(out[0].is_finite() && out[0] > 0.0 && out[1].is_nan());
    let name = rm_physstats_error_kind_name(code);
    // SAFETY: The name is a static zero-terminated string.
    assert_eq!(unsafe { core::ffi::CStr::from_ptr(name) }, c"absent_limit");
    let mut single = [7.0_f32; 2];
    // SAFETY: Live, aligned storage; detail may be null.
    let code = unsafe {
        rm_physstats_count_ratio_interval_f32(
            5,
            0,
            1.0,
            1.0,
            0.9,
            1,
            1.0,
            1.0,
            &raw mut single,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_PHYSSTATS_ABSENT_LIMIT);
    assert!(single[1].is_nan());
    // The hardness ratio has no absent limit: the upper limit is 1.
    // SAFETY: Live, aligned, separate storage.
    let code = unsafe {
        rm_physstats_hardness_ratio_interval(
            5,
            0,
            1.0,
            1.0,
            0.9,
            0,
            1.0,
            1.0,
            &raw mut out,
            &raw mut detail,
        )
    };
    assert_eq!(code, RM_PHYSSTATS_OK);
    assert_eq!(out[1], 1.0);
}

#[test]
fn invalid_input_and_null_write_no_number() {
    let mut out = [7.0_f64; 2];
    let mut detail = zero();
    // SAFETY: Live, aligned, separate storage.
    let code = unsafe {
        rm_physstats_count_ratio_interval(
            0,
            0,
            1.0,
            1.0,
            0.9,
            0,
            1.0,
            1.0,
            &raw mut out,
            &raw mut detail,
        )
    };
    assert_eq!(code & 255, RM_PHYSSTATS_INVALID_INPUT);
    // SAFETY: Live, aligned, separate storage.
    let code2 = unsafe {
        rm_physstats_count_ratio_interval(
            3,
            4,
            1.0,
            1.0,
            0.9,
            9,
            1.0,
            1.0,
            &raw mut out,
            &raw mut detail,
        )
    };
    assert_eq!(code2 & 255, RM_PHYSSTATS_INVALID_INPUT);
    assert_eq!(out, [7.0, 7.0]);
    // SAFETY: A null output is allowed to be checked; detail is live.
    let code = unsafe {
        rm_physstats_hardness_ratio_interval(
            3,
            4,
            1.0,
            1.0,
            0.9,
            0,
            1.0,
            1.0,
            core::ptr::null_mut(),
            &raw mut detail,
        )
    };
    assert_eq!(code & 255, RM_PHYSSTATS_NULL_POINTER);
}
