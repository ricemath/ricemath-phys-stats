//! Given the Ada user page, each function with an uncertainty form in `ada/` is named with one
//! plain call and one call with an uncertainty.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Names of the functions declared in the Ada `Uncertain` specification.
fn ada_forms() -> Vec<String> {
    let spec =
        fs::read_to_string(root().join("ada/src/ricemath_phys_stats-uncertain.ads")).unwrap();
    spec.lines()
        .filter_map(|l| l.trim_start().strip_prefix("function "))
        .map(|r| {
            r.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()
                .unwrap()
                .to_owned()
        })
        .filter(|n| !matches!(n.as_str(), "Exact" | "Image" | "Std_Dev_Of"))
        .collect()
}

#[test]
fn page_shows_each_uncertainty_form() {
    if !root().join("ada").is_dir() {
        println!("Ada documentation check skipped: ada/ is absent from this package.");
        return;
    }
    let page = fs::read_to_string(root().join("docs/ada.md")).unwrap();
    let forms = ada_forms();
    assert!(forms.len() >= 20, "found {forms:?}");
    for name in forms {
        let rows: Vec<&str> = page
            .lines()
            .filter(|l| l.starts_with(&format!("| `{name}` |")))
            .collect();
        assert_eq!(rows.len(), 1, "page row of {name}");
        let cells: Vec<&str> = rows[0].split('|').map(str::trim).collect();
        assert!(cells[2].contains(&name), "plain call of {name}");
        assert!(
            cells[3].contains(&format!("Unc.{name}")),
            "uncertain call of {name}"
        );
    }
}
