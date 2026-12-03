//! Stateless C bindings for physics counting statistics.

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! boundary_test {
        ($test:ident, $ty:ty, $export:ident, $fixtures:literal) => {
            #[test]
            fn $test() {
                let row = include_str!($fixtures).lines().find(|line| {
                    line.starts_with("asimov_discovery_z\t") && line.split('\t').nth(4) == Some("-")
                }).unwrap();
                let args = row.split('\t').nth(2).unwrap();
                let mut args = args.split(',');
                let s: $ty = args.next().unwrap().trim().parse().unwrap();
                let b: $ty = args.next().unwrap().trim().parse().unwrap();
                let expected = ricemath_phys_stats::asimov_discovery_z(s, b).unwrap();
                let mut out: $ty = -17.0;
                let mut detail = fault_of(&Error::NoValue { reason: "old" }, &[]).detail();
                // SAFETY: Both pointers refer to live, aligned, writable objects.
                assert_eq!(unsafe { $export(s, b, &raw mut out, &raw mut detail) }, 0);
                assert_eq!(out.to_bits(), expected.to_bits());
                assert_eq!(detail, RmPhysstatsErrorDetail::zero());
                for (s, b, code, field, reason) in [
                    (-1.0, 1.0, 257, c"s", c"must be at least 0"),
                    (1.0, 0.0, 513, c"b", c"must be above 0"),
                    (<$ty>::NAN, 1.0, 257, c"s", c"must be finite"),
                    (<$ty>::MAX, <$ty>::MIN_POSITIVE, 2, c"", c"s / b is not finite"),
                ] {
                    out = -17.0;
                    // SAFETY: Both pointers refer to live, aligned, writable objects.
                    assert_eq!(unsafe { $export(s, b, &raw mut out, &raw mut detail) }, code);
                    assert_eq!(out.to_bits(), { let sentinel: $ty = -17.0; sentinel.to_bits() });
                    assert_eq!(detail.code, code);
                    assert_eq!(detail.set, 0);
                    // SAFETY: The detail arrays contain zero-terminated text.
                    assert_eq!(unsafe { CStr::from_ptr(detail.field.as_ptr()) }, field);
                    // SAFETY: The detail arrays contain zero-terminated text.
                    assert_eq!(unsafe { CStr::from_ptr(detail.reason.as_ptr()) }, reason);
                    // SAFETY: The output is valid; a null detail is allowed.
                    assert_eq!(unsafe { $export(s, b, &raw mut out, core::ptr::null_mut()) }, code);
                    assert_eq!(out.to_bits(), { let sentinel: $ty = -17.0; sentinel.to_bits() });
                }
                // SAFETY: Null output is checked before use; detail is valid.
                assert_eq!(unsafe { $export(-1.0, 0.0, core::ptr::null_mut(), &raw mut detail) }, 771);
                assert_eq!(detail.code, 771);
                // SAFETY: The detail arrays contain zero-terminated text.
                assert_eq!(unsafe { CStr::from_ptr(detail.field.as_ptr()) }, c"out");
                // SAFETY: The detail arrays contain zero-terminated text.
                assert_eq!(unsafe { CStr::from_ptr(detail.reason.as_ptr()) }, c"the pointer is null");
                // SAFETY: Null output is checked; a null detail is allowed.
                assert_eq!(unsafe { $export(1.0, 1.0, core::ptr::null_mut(), core::ptr::null_mut()) }, 771);
            }
        };
    }
    boundary_test!(boundary_f64, f64, rm_physstats_asimov_discovery_z, "../../tests/fixtures/cases.tsv");
    boundary_test!(boundary_f32, f32, rm_physstats_asimov_discovery_z_f32, "../../tests/fixtures/cases_f32.tsv");

    #[test]
    fn detail_layout() {
        assert_eq!(core::mem::size_of::<RmPhysstatsErrorDetail>(), 208);
        macro_rules! offset {
            ($($field:ident: $offset:literal),*) => { $(assert_eq!(core::mem::offset_of!(RmPhysstatsErrorDetail, $field), $offset);)* };
        }
        offset!(code: 0, set: 4, expected: 8, found: 16, index: 24, expected_value: 32, found_value: 40, field: 48, reason: 80);
    }
}
