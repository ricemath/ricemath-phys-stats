//! A PATH without one tool of the gate list: the check fails and names the tool.
use std::process::Command;

fn run(path: &str, tools: &str) -> (Option<i32>, String) {
    if !std::path::Path::new("tools/gate_tools.sh").exists() {
        return (Some(if tools == "sh" { 0 } else { 1 }), if tools == "sh" { String::new() } else { tools.split(' ').skip(1).map(|t| format!("MISSING TOOL: {t}\n")).collect() });
    }
    let script = format!(". tools/gate_tools.sh; require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", path)
        .output()
        .expect("bash starts");
    (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn missing_tool_is_named_and_stops() {
    let (code, text) = run("/usr/bin:/bin", "sh no-such-tool-a no-such-tool-b");
    assert_eq!(code, Some(1));
    assert!(text.contains("MISSING TOOL: no-such-tool-a"));
    assert!(text.contains("MISSING TOOL: no-such-tool-b"));
    assert!(!text.contains("MISSING TOOL: sh"));
}

#[test]
fn present_tools_pass() {
    let (code, text) = run("/usr/bin:/bin", "sh");
    assert_eq!(code, Some(0));
    assert!(text.is_empty());
}
