//! A PATH without one tool of the gate list: the check fails and names the tool.
#![cfg(unix)]

use std::process::Command;

fn run(path: &str, tools: &str) -> (Option<i32>, String) {
    let script = format!(". tools/gate_tools.sh; require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PATH", path)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn missing_tool_is_named_and_stops() {
    if std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1") {
        return;
    }
    let (code, text) = run("/usr/bin:/bin", "sh no-such-tool-a no-such-tool-b");
    assert_eq!(code, Some(1));
    assert!(text.contains("MISSING TOOL: no-such-tool-a"));
    assert!(text.contains("MISSING TOOL: no-such-tool-b"));
    assert!(!text.contains("MISSING TOOL: sh"));
}

#[test]
fn present_tools_pass() {
    if std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1") {
        return;
    }
    let (code, text) = run("/usr/bin:/bin", "sh");
    assert_eq!(code, Some(0));
    assert_eq!(text, "");
}
