//! Given a small header and an Ada directory, the comparison tool lists each missing form once,
//! sorted, and counts the `_f32` form with its f64 form.

#[cfg(unix)]
mod tool_present;

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
fn run_tool(header: &str, ada: &str, tag: &str) -> (bool, String) {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(tag);
    let (h, a) = (root.join("include"), root.join("ada"));
    fs::create_dir_all(&h).unwrap();
    fs::create_dir_all(&a).unwrap();
    fs::write(h.join("t.h"), header).unwrap();
    fs::write(a.join("pkg-uncertain.ads"), ada).unwrap();
    let tool = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools/ada_uncertain_missing.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg(&h)
        .arg(&a)
        .output()
        .unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

#[cfg(unix)]
const HEADER: &str = "int rm_phys_stats_zeta_u(double a);\n\
int rm_phys_stats_zeta_f32_u(float a);\n\
int rm_phys_stats_zeta_propagate(double a);\n\
int rm_phys_stats_alpha_f32_propagate(float a);\n\
int rm_phys_stats_mid_u(double a);\n\
int rm_phys_stats_plain(double a);\n";

#[cfg(unix)]
#[test]
fn tool_lists_missing_ada_forms() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (ok, out) = run_tool(
        HEADER,
        "function Mid (X : Real) return Real;\n",
        "ada-list-1",
    );
    assert!(ok);
    assert_eq!(out, "alpha\nzeta\n");
}

#[cfg(unix)]
#[test]
fn tool_prints_nothing_when_all_present() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let ada =
        "function Alpha return Real;\nfunction ZETA return Real;\nfunction Mid return Real;\n";
    let (ok, out) = run_tool(HEADER, ada, "ada-list-2");
    assert!(ok);
    assert_eq!(out, "");
}
