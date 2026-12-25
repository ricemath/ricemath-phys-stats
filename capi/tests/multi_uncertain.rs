//! Given the multi-output uncertainty exports, when the C99 program `multi_uncertain.c` replays the
//! reference rows, edge cases and four threads against the static library, then it exits zero;
//! the declarations come from the generator and every export symbol exists in both precisions.
#![cfg(test)]

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
use std::path::{Path, PathBuf};
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
fn library() -> Option<PathBuf> {
    let lib = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| root().join("target"), PathBuf::from)
        .join("release/libricemath_phys_stats_capi.a");
    let have_cc = tool_present::tool_present("cc", "--version");
    (have_cc && lib.is_file()).then_some(lib)
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn multi_declarations_are_current() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gen_capi_uncertain.py", "--check"])
        .current_dir(root())
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_replay_edges_and_threads() {
    let Some(lib) = library() else {
        assert!(
            std::env::var_os("RM_PAGES_STRICT").is_none(),
            "cc or the release library is missing"
        );
        return;
    };
    let dir = std::env::temp_dir().join(format!("rm-multi-u-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temporary folder");
    let exe = dir.join("multi_uncertain");
    let build = Command::new("cc")
        .args([
            "-std=c99",
            "-D_POSIX_C_SOURCE=200809L",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-I",
        ])
        .arg(root().join("capi/include"))
        .arg(root().join("tests/c/multi_uncertain.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("cc runs");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe)
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .output()
        .expect("program runs");
    let text = String::from_utf8_lossy(&run.stderr).to_string();
    assert!(
        run.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&run.stdout)
    );
    let _ = std::fs::remove_dir_all(&dir);
}
