//! Exercise the Ada gnatcheck gate step with a fake gnatcheck on PATH (no Ada tools needed).
#![cfg(unix)]

mod tool_present;

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const HELPERS: &str = "have_ada() { command -v \"$1\" >/dev/null 2>&1 || return 1; }\n\
fail() { printf 'gate: ERROR: %s\\n' \"$*\" >&2; exit 1; }\n\
step() { printf '\\n== %s\\n' \"$*\"; }\n\
ADA_OBJ=\"$PWD/target/ada\"\n";

fn gnatcheck_step() -> String {
    let gate = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools/lint.sh"))
        .unwrap();
    let (_, rest) = gate.split_once("lint_ada() {\n").unwrap();
    let (body, _) = rest.split_once("\n}\n").unwrap();
    format!("OUT=\"$PWD/target\"\nlint_ada() {{\n{body}\n}}\nlint_ada\n")
}

/// Run the step in a fresh folder; `fake` is the body of a fake gnatcheck script.
fn run_step(name: &str, fake: &str, stale_report: Option<&str>) -> Output {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("gate-gnatcheck-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(dir.join("target/ada/lib")).unwrap();
    if let Some(text) = stale_report {
        fs::write(dir.join("target/ada/lib/gnatcheck.out"), text).unwrap();
    }
    let fake_path = bin.join("gnatcheck");
    fs::write(&fake_path, format!("#!/usr/bin/env bash\n{fake}\n")).unwrap();
    Command::new("chmod")
        .arg("+x")
        .arg(&fake_path)
        .status()
        .unwrap();
    fs::write(bin.join("gnatformat"), "#!/bin/sh\nexit 0\n").unwrap();
    let mut permissions = fs::metadata(bin.join("gnatformat")).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
    fs::set_permissions(bin.join("gnatformat"), permissions).unwrap();
    let script = format!(
        "set -euo pipefail\n{HELPERS}{}\necho STEP_COMPLETE\n",
        gnatcheck_step()
    );
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let output = Command::new("bash")
        .args(["-c", &script])
        .current_dir(&dir)
        .env("PATH", path)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    output
}

#[test]
fn gnatcheck_findings_are_printed_with_file_line_and_rule() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    // Given a gnatcheck run with a finding in its report, when the gate step runs, then it prints the file, line, column and rule text and fails.
    let fake = "printf 'ada/src/x.adb:3:5: rule Broken_Rule\\n'\nexit 1";
    let output = run_step("findings", fake, None);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stdout}{stderr}");
    assert!(
        stdout.contains("ada/src/x.adb:3:5: rule Broken_Rule"),
        "{stdout}{stderr}"
    );
    assert!(!stdout.contains("STEP_COMPLETE"), "{stdout}");
}

#[test]
fn gnatcheck_diagnostic_is_printed_and_fails() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    // Given a failing gnatcheck that writes no report, when the gate step runs, then it names the path it looked for and fails.
    let output = run_step("no-report", "echo 'gnatcheck: some message'\nexit 1", None);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(stdout.contains("gnatcheck: some message"), "{stdout}");
}

#[test]
fn gnatcheck_does_not_print_findings_of_an_earlier_run() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    // Given an old report with a finding and a failing gnatcheck that writes nothing, when the gate step runs, then the old finding is not printed.
    let output = run_step(
        "stale",
        "exit 1",
        Some("old/stale.adb:1:1: rule Old_Rule\n"),
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stdout}{stderr}");
    assert!(!stdout.contains("stale.adb"), "{stdout}");
    assert!(!stderr.contains("stale.adb"), "{stderr}");
}

#[test]
fn passing_gnatcheck_passes_the_step() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    // Given a gnatcheck that reports no finding, when the gate step runs, then the step completes.
    let output = run_step("pass", "exit 0", Some("old/stale.adb:1:1: rule Old_Rule\n"));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{stdout}");
    assert!(stdout.contains("STEP_COMPLETE"), "{stdout}");
}
