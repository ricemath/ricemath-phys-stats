//! Given the C headers in `capi/include/` and the packages in `ada/`, each function with a `_u` or
//! `_propagate` form has an Ada form, or is in the reasoned list below. The comparison is made by
//! `tools/ada_uncertain_missing.py`; this file does not repeat it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Functions that cannot have an Ada uncertainty form, each with its reason.
/// "Not written yet" is not a reason. An uncertainty form in Ada is a same-name overload of a plain
/// Ada function; these three plain functions are outside the Ada language scope (docs/ada.md lists
/// them under "Not in this language"), so no overload exists.
const REASONED: &[(&str, &str)] = &[
    (
        "cls_values",
        "no plain Ada function: listed under Not in this language in docs/ada.md",
    ),
    (
        "cls_upper_limit",
        "no plain Ada function: listed under Not in this language in docs/ada.md",
    ),
    (
        "cls_expected_limits",
        "no plain Ada function: listed under Not in this language in docs/ada.md",
    ),
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Names the comparison tool prints for a header folder and an Ada folder.
fn missing(header: &Path, ada: &Path) -> Vec<String> {
    let tool = root().join("tools/ada_uncertain_missing.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg(header)
        .arg(ada)
        .output()
        .unwrap();
    assert!(out.status.success(), "comparison tool failed");
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Entries of the reasoned list that have no true reason.
fn bad_reasons(list: &[(&str, &str)]) -> Vec<String> {
    list.iter()
        .filter(|(_, why)| {
            let w = why.trim().to_ascii_lowercase();
            w.is_empty() || w.contains("not written yet")
        })
        .map(|(name, _)| (*name).to_owned())
        .collect()
}

/// Names that are missing and not in the list; empty when the check passes.
fn unexplained(header: &Path, ada: &Path, list: &[(&str, &str)]) -> Vec<String> {
    missing(header, ada)
        .into_iter()
        .filter(|n| !list.iter().any(|(name, _)| name == n))
        .collect()
}

#[test]
fn each_c_uncertainty_form_has_an_ada_form() {
    let gone = unexplained(&root().join("capi/include"), &root().join("ada"), REASONED);
    assert!(
        gone.is_empty(),
        "no Ada uncertainty form for: {}",
        gone.join(", ")
    );
}

#[test]
fn check_fails_when_one_form_is_removed() {
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ada-cover-copy");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let spec =
        fs::read_to_string(root().join("ada/src/ricemath_phys_stats-uncertain.ads")).unwrap();
    let marker = "function Normal_Sf";
    assert!(spec.contains(marker));
    fs::write(
        tmp.join("ricemath_phys_stats-uncertain.ads"),
        spec.replace(marker, "function Renamed_Away"),
    )
    .unwrap();
    let gone = unexplained(&root().join("capi/include"), &tmp, REASONED);
    assert!(gone.iter().any(|n| n == "normal_sf"), "got {gone:?}");
}

#[test]
fn exception_without_a_true_reason_fails() {
    let list = [
        ("alpha", ""),
        ("beta", "Not written yet"),
        ("gamma", "needs a vector input"),
    ];
    assert_eq!(bad_reasons(&list), ["alpha", "beta"]);
    assert_eq!(bad_reasons(REASONED).len(), 0);
}

#[test]
fn gate_runs_the_coverage_test() {
    let gate = fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    assert!(gate.contains("cargo test --offline --locked $J --workspace"));
}
