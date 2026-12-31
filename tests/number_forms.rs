//! Number-form inventories, public exports, exact inputs and unchanged native precision.

use ricemath_phys_stats::{Fraction, normal_sf, normal_sf_ratio, poisson_pmf, poisson_pmf_ratio};
use std::path::Path;

#[path = "support/number_forms.rs"]
mod support;

#[test]
fn given_inventories_when_read_then_every_form_is_present_or_explained() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("SKIP: docs/number-forms/ is absent from the unpacked crate");
        return;
    }
    let exports = std::fs::read_to_string(root.join("src/lib.rs")).unwrap();
    for name in support::generated_names() {
        assert!(
            exports
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|word| word == name),
            "missing root export: {name}"
        );
    }
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for row in text.lines().skip(1).filter(|row| !row.starts_with('#')) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{}: {row}", path.display());
            assert!(!cells.contains(&"?"), "{}: {row}", path.display());
            for form in &cells[1..6] {
                assert!(!form.is_empty(), "{}: {row}", path.display());
                if *form == "-" {
                    assert!(!cells[8].is_empty(), "missing reason: {row}");
                }
            }
            assert!(!cells[7].is_empty(), "missing example: {row}");
        }
    }
}

#[test]
fn given_integer_widths_and_a_fraction_when_called_then_plain_bits_match() {
    let expected = normal_sf(2.0_f64).unwrap().to_bits();
    for result in [
        normal_sf_ratio(2_i32),
        normal_sf_ratio(2_u32),
        normal_sf_ratio(2_i64),
        normal_sf_ratio(2_u64),
        normal_sf_ratio((4, 2)),
        normal_sf_ratio(Fraction::new(4, 2).unwrap()),
    ] {
        assert_eq!(result.unwrap().to_bits(), expected);
    }
    assert_eq!(
        poisson_pmf_ratio(3, (2, 3)).unwrap().to_bits(),
        poisson_pmf(3, 2.0_f64 / 3.0).unwrap().to_bits()
    );
    // Native single precision remains available through the original generic function.
    assert_eq!(normal_sf(0.0_f32).unwrap().to_bits(), 0.5_f32.to_bits());
}

#[test]
fn given_invalid_exact_inputs_when_called_then_the_input_is_named() {
    for result in [
        normal_sf_ratio((1, 0)),
        normal_sf_ratio(9_007_199_254_740_993_i64),
    ] {
        assert!(result.unwrap_err().to_string().contains('z'));
    }
    assert!(
        poisson_pmf_ratio(3, (1, 0))
            .unwrap_err()
            .to_string()
            .contains("mu")
    );
}
