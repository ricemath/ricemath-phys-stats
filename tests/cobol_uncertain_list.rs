//! Given the C headers and the COBOL copybooks, the comparison tool lists the functions with a
//! `_u` or `_propagate` form and the ones that miss a COBOL -U entry.

#[cfg(unix)]
mod tool_present;

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
fn run_tool(header: &str, cob: &str, tag: &str, all: bool) -> (bool, String) {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(tag);
    let (h, c) = (root.join("include"), root.join("cobol"));
    fs::create_dir_all(&h).unwrap();
    fs::create_dir_all(&c).unwrap();
    fs::write(h.join("t.h"), header).unwrap();
    fs::write(c.join("u.cpy"), cob).unwrap();
    tool(&h, &c, all)
}

#[cfg(unix)]
fn tool(h: &std::path::Path, c: &std::path::Path, all: bool) -> (bool, String) {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools/cobol_uncertain_missing.py");
    let mut cmd = Command::new("python3");
    cmd.arg("-I").arg(script).arg(h).arg(c);
    if all {
        cmd.arg("--all");
    }
    let out = cmd.output().unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

#[cfg(unix)]
const HEADER: &str = "int rm_phys_stats_zeta_u(double a);\n\
int rm_phys_stats_zeta_f32_u(float a);\n\
int rm_phys_stats_alpha_f32_propagate(float a);\n\
int rm_phys_stats_mid_u(double a);\n\
int rm_phys_stats_plain(double a);\n";

#[cfg(unix)]
#[test]
fn lists_missing_in_header_order() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let cob = "CALL \"rm_phys_stats_mid_propagate\"\n";
    let (ok, out) = run_tool(HEADER, cob, "cob-list-1", false);
    assert!(ok);
    assert_eq!(out, "zeta\nalpha\n");
}

#[cfg(unix)]
#[test]
fn f32_call_counts_with_f64_form() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let cob = "CALL \"rm_phys_stats_zeta_f32_propagate\"\nCALL \"rm_phys_stats_alpha_propagate\"\nCALL \"rm_phys_stats_mid_propagate\"\n";
    let (ok, out) = run_tool(HEADER, cob, "cob-list-2", false);
    assert!(ok);
    assert_eq!(out, "");
}

#[cfg(unix)]
#[test]
fn repository_has_all_functions_in_cobol() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (h, c) = (root.join("capi/include"), root.join("cobol"));
    let (ok, all) = tool(&h, &c, true);
    assert!(ok);
    assert_eq!(all.lines().count(), 28);
    let (ok, out) = tool(&h, &c, false);
    assert!(ok);
    assert_eq!(out, "", "functions without a COBOL -U form");
}
