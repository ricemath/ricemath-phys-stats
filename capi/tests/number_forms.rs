//! Number forms must be generated for every scalar binding in the index.
#[test]
fn scalar_ratio_forms_are_declared() {
    let header = include_str!("../include/ricemath_physstats.h");
    assert!(header.contains("rm_physstats_normal_sf_ratio("));
    assert!(header.contains("rm_physstats_normal_sf_i64("));
    assert!(header.contains("typedef struct rm_ratio"));
}
