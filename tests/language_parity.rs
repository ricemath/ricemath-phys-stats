//! Repository language parity regressions, including isolated Git merge and gap-file checks.

use std::path::Path;
use std::process::Command;

#[test]
fn given_language_gaps_when_checked_then_independent_files_preserve_strict_parity() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tool = root.join("tools/check_language_functions.py");
    if !tool.is_file() && !root.join(".git").exists() {
        eprintln!("SKIP: repository tool is absent from the packaged crate");
        return;
    }
    for mode in [Some("--self-test"), None] {
        let mut command = Command::new("python3");
        command.arg("-I").arg(&tool).current_dir(root);
        if let Some(mode) = mode {
            command.arg(mode);
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "language parity {mode:?}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
