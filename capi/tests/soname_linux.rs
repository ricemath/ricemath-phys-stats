//! Given a Linux build of the C library, when it is read with `readelf -d`, then its SONAME is
//! lib<name>.so, and a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_phys_stats_capi.so";

/// Stops the test with a message; `panic!` and `expect` are not used in this file.
fn fail(msg: &str) -> ! {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "{msg}");
    std::process::exit(1)
}

fn readelf(path: &Path) -> String {
    let Ok(out) = Command::new("readelf").arg("-d").arg(path).output() else {
        fail("readelf must be installed")
    };
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Returns the names inside `[...]` of the lines that contain `label`.
fn bracketed(text: &str, label: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.contains(label))
        .filter_map(|l| {
            let start = l.find('[')?;
            let end = l.find(']')?;
            Some(l[start + 1..end].to_string())
        })
        .collect()
}

/// Returns the shared library of the build, in release or debug, built by cargo.
fn library() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("target");
    for profile in ["release", "debug"] {
        let p = root.join(profile).join(SHORT);
        if p.exists() {
            return p;
        }
    }
    fail("build the library first: cargo build -p ricemath-phys-stats-capi")
}

#[test]
fn soname_is_the_short_name() {
    let lib = library();
    let names = bracketed(&readelf(&lib), "Library soname:");
    assert_eq!(names, vec![SHORT.to_string()], "{}", lib.display());
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let lib = library();
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out_dir = std::env::temp_dir().join(format!("rm-soname-{}", std::process::id()));
    if std::fs::create_dir_all(&out_dir).is_err() {
        fail("temporary folder");
    }
    let exe = out_dir.join("smoke-full-path");
    let Ok(status) = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(manifest.join("include"))
        .arg(manifest.join("tests").join("smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()
    else {
        fail("cc must be installed")
    };
    assert!(status.success(), "linking with the full path failed");
    let needed = bracketed(&readelf(&exe), "Shared library:");
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
    let _ = std::fs::remove_dir_all(&out_dir);
}
