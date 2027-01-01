//! Coverage of the language folders: each numerical function of the C header is in `ada/`,
//! `wasm/`, `excel/` and `perl/`, or has a short reason in the exception list of its folder.
//! Given a folder text without a function, the check fails and names the function.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The names of the numerical C functions without the prefix and without the `_f32` form.
fn c_names() -> Vec<String> {
    let text = read(&root().join("capi/include/ricemath_physstats.h"));
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(at) = line.find("rm_physstats_") else {
            continue;
        };
        let rest = &line[at + "rm_physstats_".len()..];
        let Some(end) = rest.find('(') else { continue };
        let name = &rest[..end];
        // The forms of this language come with its own task.
        if ["_ratio", "_i64"].iter().any(|suffix| {
            name.strip_suffix(suffix)
                .is_some_and(|base| text.contains(&format!("rm_physstats_{base}(")))
        }) {
            continue;
        }
        let utility = matches!(name, "error_kind" | "error_kind_name" | "version");
        if !utility && !name.ends_with("_f32") && !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
    }
    names
}

fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in name.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

fn files(dir: &str, suffix: &str) -> String {
    let mut text = String::new();
    let mut stack = vec![root().join(dir)];
    while let Some(d) = stack.pop() {
        let Ok(entries) = fs::read_dir(&d) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.to_string_lossy().ends_with(suffix) {
                text.push_str(&read(&p));
            }
        }
    }
    text
}

/// The names that `has` does not find in the text and that have no exception.
fn missing(
    names: &[String],
    text: &str,
    has: fn(&str, &str) -> bool,
    exceptions: &[(&str, &str)],
) -> Vec<String> {
    names
        .iter()
        .filter(|n| {
            !has(text, n)
                && !exceptions
                    .iter()
                    .any(|(e, reason)| e == n && !reason.is_empty())
        })
        .cloned()
        .collect()
}

fn ada_has(text: &str, name: &str) -> bool {
    text.to_lowercase().contains(&format!("function {name} "))
        || text.to_lowercase().contains(&format!("function {name}\n"))
        || text.to_lowercase().contains(&format!("function {name} ("))
}
fn js_has(text: &str, name: &str) -> bool {
    text.contains(&format!("'{}'", camel(name)))
}
fn excel_has(text: &str, name: &str) -> bool {
    text.contains(&format!("@customfunction {}\n", name.to_uppercase()))
}
fn perl_has(text: &str, name: &str) -> bool {
    text.contains(name)
}

/// The two ratio functions are in the C library first; the other languages follow in later tasks.
const RATIO_PENDING: [(&str, &str); 2] = [
    (
        "count_ratio_interval",
        "the binding is made over the C library in a later task",
    ),
    (
        "hardness_ratio_interval",
        "the binding is made over the C library in a later task",
    ),
];

const ADA_EXCEPTIONS: [(&str, &str); 4] = [
    (
        "cls_upper_limit",
        "solves for a limit with a root search; the Ada page lists it as not in Ada",
    ),
    (
        "cls_expected_limits",
        "solves for limits with a root search; the Ada page lists it as not in Ada",
    ),
    RATIO_PENDING[0],
    RATIO_PENDING[1],
];

#[test]
fn every_c_function_is_in_each_folder() {
    let names = c_names();
    assert!(
        names.len() >= 40,
        "the header was read: {} names",
        names.len()
    );
    let ada = files("ada/src", ".ads");
    let js = files("wasm/js", "phys-stats.js");
    let excel = files("excel/src", ".ts");
    let perl = files("perl/lib", ".pm");
    assert_eq!(
        missing(&names, &ada, ada_has, &ADA_EXCEPTIONS),
        Vec::<String>::new(),
        "ada/"
    );
    assert_eq!(
        missing(&names, &js, js_has, &RATIO_PENDING),
        Vec::<String>::new(),
        "wasm/"
    );
    assert_eq!(
        missing(&names, &excel, excel_has, &RATIO_PENDING),
        Vec::<String>::new(),
        "excel/"
    );
    assert_eq!(
        missing(&names, &perl, perl_has, &RATIO_PENDING),
        Vec::<String>::new(),
        "perl/"
    );
}

#[test]
fn a_folder_without_a_function_fails_and_names_it() {
    let names = c_names();
    let js = files("wasm/js", "phys-stats.js").replace("'cstatExpected'", "'removed'");
    assert_eq!(
        missing(&names, &js, js_has, &RATIO_PENDING),
        vec!["cstat_expected".to_string()]
    );
    let excel = files("excel/src", ".ts").replace("@customfunction CASH\n", "");
    assert_eq!(
        missing(&names, &excel, excel_has, &RATIO_PENDING),
        vec!["cash".to_string()]
    );
    let ada = files("ada/src", ".ads")
        .to_lowercase()
        .replace("function cls_values", "function other");
    assert_eq!(
        missing(&names, &ada, ada_has, &ADA_EXCEPTIONS),
        vec!["cls_values".to_string()]
    );
    // An exception without a reason does not count.
    assert_eq!(
        missing(&names, "", perl_has, &[("cash", "")])
            .first()
            .map(String::as_str),
        Some("asimov_discovery_z")
    );
}
