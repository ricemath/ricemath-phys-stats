//! Exercise the optional JavaScript gate step with absent inputs and missing tools.
#![cfg(unix)]

mod tool_present;

use std::process::Command;

fn javascript_step(setup: &str) -> String {
    let gate = include_str!("../tools/gate.sh");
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
    // Given no node, when the gate checks tools, then it fails before running any step.
    let gate = include_str!("../tools/gate.sh");
    let (_, rest) = gate.split_once("fail() ").unwrap();
    let (preflight, _) = rest
        .split_once("require_target thumbv7em-none-eabihf\n")
        .unwrap();
    let script = format!(
        "set -euo pipefail\n\
         command() {{ if [[ \"$2\" == node ]]; then return 1; fi; return 0; }}\n\
         fail() {preflight}\necho STEP_COMPLETE\n"
    );
    let output = Command::new("bash").args(["-c", &script]).output().unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("gate: ERROR: required tool node is not installed"),
        "{stderr}"
    );
    assert!(!stdout.contains("STEP_COMPLETE"), "{stdout}");
    assert!(!stdout.contains("SKIPPED"), "{stdout}");
    assert!(!stderr.contains("SKIPPED"), "{stderr}");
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
