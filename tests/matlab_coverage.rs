//! Coverage of the MATLAB folder: every `rm_physstats_*` function of the C header has a function
//! file in `matlab/generated/+ricemath/+physstats/`, or it is in the list of exceptions below with
//! a reason.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Functions of the C header that the MATLAB folder does not offer, each with a reason a user can read.
const EXCEPTIONS: &[(&str, &str)] = &[(
    "error_kind",
    "maps an error code to its kind name; MATLAB errors already carry the kind in their identifier",
)];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// Names of the `rm_physstats_` functions of the C header, without the prefix and without `_f32`.
fn header_names(header: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in header.lines() {
        let Some(start) = line.find("rm_physstats_") else {
            continue;
        };
        if !line.starts_with("int32_t ") && !line.starts_with("/* ") {
            continue;
        }
        let rest = &line[start + "rm_physstats_".len()..];
        let Some(end) = rest.find('(') else { continue };
        let name = &rest[..end];
        // The forms of this language come with its own task.
        if ["_ratio", "_i64"].iter().any(|suffix| {
            name.strip_suffix(suffix)
                .is_some_and(|base| header.contains(&format!("rm_physstats_{base}(")))
        }) {
            continue;
        }
        if !name.is_empty()
            && !name.ends_with("_f32")
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            names.insert(name.to_string());
        }
    }
    names
}

/// Names of the `.m` files in a folder, without the extension.
fn folder_names(names: &[String]) -> BTreeSet<String> {
    names.iter().cloned().collect()
}

/// Functions of the header that neither the folder nor the exception list covers.
fn missing(header: &BTreeSet<String>, folder: &BTreeSet<String>) -> Vec<String> {
    header
        .iter()
        .filter(|name| !folder.contains(*name) && !EXCEPTIONS.iter().any(|(e, _)| e == name))
        .cloned()
        .collect()
}

fn matlab_folder_names() -> Vec<String> {
    let dir = root().join("matlab/generated/+ricemath/+physstats");
    let mut names = Vec::new();
    for entry in fs::read_dir(&dir).expect("MATLAB function folder") {
        let path = entry.expect("directory entry").path();
        if path.extension().is_some_and(|e| e == "m") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                names.push(stem.to_string());
            }
        }
    }
    names
}

#[test]
fn every_header_function_has_a_matlab_file_or_a_reason() {
    let header =
        fs::read_to_string(root().join("capi/include/ricemath_physstats.h")).expect("C header");
    let wanted = header_names(&header);
    assert!(
        wanted.contains("cash") && wanted.contains("wstat"),
        "header parse failed"
    );
    let folder = folder_names(&matlab_folder_names());
    let gap = missing(&wanted, &folder);
    assert!(
        gap.is_empty(),
        "MATLAB folder has no function file for: {gap:?}"
    );
    for name in ["cash", "cstat", "cstat_expected", "wstat"] {
        assert!(
            folder.contains(name),
            "MATLAB function file missing: {name}"
        );
    }
}

#[test]
fn a_copy_without_one_function_names_it() {
    let header =
        fs::read_to_string(root().join("capi/include/ricemath_physstats.h")).expect("C header");
    let wanted = header_names(&header);
    let mut folder = folder_names(&matlab_folder_names());
    folder.remove("cstat_expected");
    let gap = missing(&wanted, &folder);
    assert_eq!(gap, vec!["cstat_expected".to_string()]);
}

#[test]
fn exceptions_have_reasons() {
    for (name, reason) in EXCEPTIONS {
        assert!(!reason.trim().is_empty(), "exception {name} needs a reason");
        assert!(
            !reason.to_lowercase().contains("not written yet"),
            "exception {name}: not a reason"
        );
    }
}
