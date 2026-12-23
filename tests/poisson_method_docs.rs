//! Proves: each language page carries the `poisson_cdf` and `poisson_sf` Method text of
//! docs/pages/functions.md and does not name the incomplete gamma function there.

use std::fs;

const PAGES: [&str; 9] = [
    "docs/c-api.md",
    "docs/excel.md",
    "docs/matlab.md",
    "docs/perl.md",
    "README.md",
    "go/README.md",
    "java/README.md",
    "python/README.md",
    "wasm/js/README.md",
];

/// Return the Method text under the first heading that names `name` as a whole word.
fn method_after_heading(text: &str, name: &str) -> Option<String> {
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with('#') {
            if inside {
                return None;
            }
            inside = line
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|w| w.replace('_', "").to_lowercase() == name.replace('_', ""));
            continue;
        }
        if inside {
            if let Some(i) = line.find("Method:**") {
                return Some(line[i + "Method:**".len()..].trim().to_string());
            }
        }
    }
    None
}

fn check(name: &str) {
    let root = env!("CARGO_MANIFEST_DIR");
    let reference = fs::read_to_string(format!("{root}/docs/pages/functions.md")).unwrap();
    let want = method_after_heading(&reference, name).expect("reference Method");
    assert!(!want.contains("incomplete gamma"));
    for page in PAGES {
        let text = fs::read_to_string(format!("{root}/{page}")).unwrap();
        let got = method_after_heading(&text, name)
            .unwrap_or_else(|| panic!("{page}: no Method for {name}"));
        assert_eq!(got, want, "{page}: {name} Method differs");
        assert!(!got.contains("incomplete gamma"), "{page}");
    }
}

#[test]
fn poisson_cdf_method_matches_functions_page() {
    check("poisson_cdf");
}

#[test]
fn poisson_sf_method_matches_functions_page() {
    check("poisson_sf");
}
