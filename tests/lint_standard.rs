//! Exercise the optional JavaScript gate step with absent inputs and missing tools.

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
fn javascript_without_inputs_reports_why_it_is_skipped() {
    // Given no JavaScript inputs, when the gate step runs, then it reports the skip reason.
    let output =
        javascript_step("find() { :; }\nhave() { echo UNEXPECTED_TOOL_LOOKUP; return 1; }");
    assert!(output.contains("SKIPPED: no JavaScript files"), "{output}");
    assert!(!output.contains("UNEXPECTED_TOOL_LOOKUP"), "{output}");
    assert!(output.contains("STEP_COMPLETE"));
}

#[test]
fn javascript_with_missing_node_reports_the_tool_and_continues() {
    // Given inputs but no node, when the gate step runs, then it reports why and continues.
    let output = javascript_step(
        "find() { if [ \"$1\" != wasm/js ]; then echo tools/probe.js; fi; }\n\
         have() { echo \"SKIPPED: $1 is not installed\"; return 1; }",
    );
    assert!(
        output.contains("SKIPPED: node is not installed"),
        "{output}"
    );
    assert!(output.contains("STEP_COMPLETE"));
}

#[test]
fn javascript_inputs_run_node_and_typescript_checks() {
    // Given JavaScript and TypeScript tools, when the step runs, then both checks run.
    let output = javascript_step(
        "find() { echo wasm/js/probe.js; }\n\
         have() { return 0; }\n\
         node() { echo \"node $*\"; }\n\
         tsc() { echo \"tsc $*\"; }",
    );
    assert!(output.contains("node --check wasm/js/probe.js"), "{output}");
    assert!(
        output.contains("tsc -p tools/lint/tsconfig.lint.json"),
        "{output}"
    );
    assert!(output.contains("STEP_COMPLETE"));
}
