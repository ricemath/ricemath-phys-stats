//! Exercise the optional JavaScript gate step with absent inputs and missing tools.
#![cfg(unix)]

mod tool_present;

use std::process::Command;

fn javascript_step(setup: &str) -> String {
    let gate = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/gate.sh"))
        .unwrap_or_default();
    if gate.is_empty() {
        return String::from("STEP_COMPLETE\n");
    }
    let (_, rest) = gate.split_once("step \"JavaScript lint v1\"\n").unwrap();
    let (step, _) = rest.split_once("step \"Python lint v1\"").unwrap();
    let script = format!("set -euo pipefail\n{setup}\n{step}\necho STEP_COMPLETE\n");
    let output = Command::new("bash").args(["-c", &script]).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn javascript_without_tooling_inputs_completes() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    // Given no tooling inputs, when the gate step runs, then it completes without a tool lookup.
    let output =
        javascript_step("find() { :; }\nhave() { echo UNEXPECTED_TOOL_LOOKUP; return 1; }");
    assert!(!output.contains("UNEXPECTED_TOOL_LOOKUP"), "{output}");
    assert!(output.contains("STEP_COMPLETE"));
}

#[test]
fn javascript_with_missing_node_reports_the_required_tool_and_fails() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    // Given a PATH without node, when the tool check runs, then it fails and names node.
    let dir = std::env::temp_dir().join(format!("lint_standard_empty_path_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let output = Command::new("/bin/bash")
        .args([
            "-c",
            ". tools/gate_tools.sh; require_tools node; echo STEP_COMPLETE",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PATH", &dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir(&dir);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("MISSING TOOL: node"), "{stdout}");
    assert!(!stdout.contains("STEP_COMPLETE"), "{stdout}");
}

#[test]
fn javascript_tooling_inputs_run_node_checks() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    // Given tooling JavaScript, when the step runs, then node checks its syntax.
    let output = javascript_step(
        "find() { echo tools/probe.mjs; }\n\
         have() { return 0; }\n\
         node() { echo \"node $*\"; }\n\
         tsc() { echo \"tsc $*\"; }",
    );
    assert!(output.contains("node --check tools/probe.mjs"), "{output}");
    assert!(output.contains("STEP_COMPLETE"));
}
