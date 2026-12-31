//! Number-form inventories, public exports, exact inputs and unchanged native precision.

use ricemath_phys_stats::{
    ExactNumber, Fraction, normal_sf, normal_sf_ratio, poisson_pmf, poisson_pmf_ratio,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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

#[test]
fn given_exact_number_inputs_when_converted_then_inexact_integers_are_refused() {
    assert_eq!(
        9_007_199_254_740_992_i64.to_f64(),
        Some(9_007_199_254_740_992.0)
    );
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!((1, 0).to_f64(), None);
}

fn number_forms_tool(root: &Path, args: &[&str]) -> (bool, String) {
    let run = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/gen_number_forms.py"))
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn given_a_new_function_or_open_cell_when_checked_then_the_tool_names_it() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        eprintln!("SKIP: tools/ is absent from the unpacked crate");
        return;
    }
    if !Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|run| run.status.success())
    {
        eprintln!("SKIP: python3 is not installed");
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms-index");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(
        here.join("tools/gen_number_forms.py"),
        root.join("tools/gen_number_forms.py"),
    )
    .unwrap();
    let source = root.join("src/a.rs");
    fs::write(
        &source,
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n",
    )
    .unwrap();
    assert!(number_forms_tool(&root, &["--write", "a"]).0);
    assert_eq!(
        number_forms_tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );
    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = number_forms_tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(number_forms_tool(&root, &["--write", "a"]).0);
    let (ok, message) = number_forms_tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}
