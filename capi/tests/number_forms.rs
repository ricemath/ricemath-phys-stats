//! Coverage and ABI edge cases for the C number forms.
use ricemath_phys_stats_capi::{
    RM_PHYSSTATS_INVALID_INPUT, RM_PHYSSTATS_NULL_POINTER, RmPhysstatsErrorDetail, RmRatio,
    rm_physstats_error_kind, rm_physstats_normal_sf_i64, rm_physstats_normal_sf_ratio,
    rm_physstats_z_from_p_f32,
};

fn missing(index: &str, header: &str, coverage: &str) -> Vec<String> {
    let mut lost = Vec::new();
    for line in index.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let [_, name, plain, ..] = fields.as_slice() else {
            return vec!["bad index row".to_owned()];
        };
        if *plain == "-" {
            continue;
        }
        let row = coverage
            .lines()
            .find(|row| row.starts_with(&format!("{name}\t")));
        let Some(row) = row else {
            lost.push((*name).to_owned());
            continue;
        };
        let columns: Vec<_> = row.split('\t').collect();
        let [_, single, ratio, integer, reason] = columns.as_slice() else {
            return vec!["bad coverage row".to_owned()];
        };
        for (present, suffix) in [(single, "f32"), (ratio, "ratio"), (integer, "i64")] {
            if *present == "yes" {
                if !header.contains(&format!("rm_physstats_{name}_{suffix}(")) {
                    lost.push(format!("{name}_{suffix}"));
                }
            } else if reason.is_empty() {
                lost.push(format!("{name}_{suffix}: no reason"));
            }
        }
    }
    lost
}

#[test]
fn each_index_form_has_a_declaration_or_a_reason() {
    let index = include_str!("../../docs/number-forms.tsv");
    let header = include_str!("../include/ricemath_physstats.h");
    let coverage = include_str!("../../docs/c-number-forms.tsv");
    assert_eq!(missing(index, header, coverage), Vec::<String>::new());
    assert!(header.contains("typedef struct rm_ratio"));
    let damaged = header.replace("rm_physstats_normal_sf_ratio(", "removed(");
    assert_eq!(missing(index, &damaged, coverage), ["normal_sf_ratio"]);
    let damaged = coverage.replace(
        "normal_sf\tyes\tyes\tyes\trounded result",
        "normal_sf\tyes\t-\tyes\t",
    );
    assert_eq!(
        missing(index, header, &damaged),
        ["normal_sf_ratio: no reason"]
    );
}

#[test]
fn integer_limits_normalization_and_output_preservation() {
    let mut out = 7.0_f64;
    // SAFETY: out and detail are aligned, writable and separate.
    let mut detail: RmPhysstatsErrorDetail = unsafe { core::mem::zeroed() };
    for value in [
        RmRatio { num: 1, den: 0 },
        RmRatio {
            num: (1_i64 << 53) + 1,
            den: 1,
        },
    ] {
        // SAFETY: Live, aligned, non-overlapping output storage.
        let code = unsafe { rm_physstats_normal_sf_ratio(value, &raw mut out, &raw mut detail) };
        assert_eq!(rm_physstats_error_kind(code), RM_PHYSSTATS_INVALID_INPUT);
        assert_eq!(code, 257);
        assert_eq!(out.to_bits(), 7.0_f64.to_bits());
        assert_eq!(detail.code, code);
    }
    for value in [
        RmRatio { num: 0, den: -1 },
        RmRatio {
            num: 0,
            den: i64::MIN,
        },
    ] {
        // SAFETY: Live, aligned, non-overlapping output storage.
        assert_eq!(
            // SAFETY: Live, aligned, non-overlapping output storage.
            unsafe { rm_physstats_normal_sf_ratio(value, &raw mut out, &raw mut detail) },
            0
        );
        assert_eq!(out.to_bits(), 0.5_f64.to_bits());
        assert_eq!(detail.code, 0);
        assert_eq!(detail.set, 0);
    }
    for value in [1_i64 << 53, (1_i64 << 53) + 2, i64::from(i32::MAX)] {
        // SAFETY: Live, aligned, non-overlapping output storage.
        assert_eq!(
            // SAFETY: Live, aligned, non-overlapping output storage.
            unsafe { rm_physstats_normal_sf_i64(value, &raw mut out, core::ptr::null_mut()) },
            0
        );
    }
    // SAFETY: Required null output is detected before it can be dereferenced.
    let code = unsafe { rm_physstats_normal_sf_i64(0, core::ptr::null_mut(), &raw mut detail) };
    assert_eq!(rm_physstats_error_kind(code), RM_PHYSSTATS_NULL_POINTER);
}

#[test]
fn a_value_outside_f32_range_is_rejected_without_writing() {
    let above = f32::from_bits(0x7f80_0000); // positive infinity: the result of overflowing float input
    assert!(f64::from(f32::MAX) < f64::MAX);
    let mut out = 7.0_f32;
    // SAFETY: out is live, aligned storage; detail is optional.
    let code = unsafe { rm_physstats_z_from_p_f32(above, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(rm_physstats_error_kind(code), RM_PHYSSTATS_INVALID_INPUT);
    assert_eq!(out.to_bits(), 7.0_f32.to_bits());
}
