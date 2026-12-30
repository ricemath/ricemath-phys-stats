//! The review gate scope: `tools/gate_scope.py --self-test` checks its rules against `tools/gate.sh`.

use std::path::PathBuf;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        println!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            println!("skipped: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .args(["-I"])
        .arg(&script)
        .arg("--self-test")
        .current_dir(&root)
        .output()
        .expect("run gate_scope self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
