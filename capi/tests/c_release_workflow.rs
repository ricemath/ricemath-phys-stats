//! Given `.github/workflows/c-release.yml` and `docs/c-api.md`, when they are read,
//! then the workflow keeps its release rules and the page documents the archives.
#![cfg(test)]

#[cfg(unix)]
mod tool_present;

use std::path::Path;

fn read(rel: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Returns the problems found in a workflow text. An empty list means it is good.
fn problems(w: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            bad.push(format!("missing trigger {t}"));
        }
    }
    for line in w
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            bad.push(format!("unpinned: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "SHA256SUMS.txt",
    ] {
        if !w.contains(t) {
            bad.push(format!("missing {t}"));
        }
    }
    let release = w.split("\n  release:\n").nth(1).unwrap_or("");
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .unwrap_or("");
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        bad.push("release job is not gated on push".to_string());
    }
    bad
}

#[test]
fn workflow_is_good() {
    let bad = problems(&read(".github/workflows/c-release.yml"));
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn workflow_check_fails_on_bad_text() {
    let w = read(".github/workflows/c-release.yml");
    let ungated = w.replace(
        "github.event_name == 'push'",
        "github.event_name == 'workflow_dispatch'",
    );
    let found = problems(&ungated);
    assert!(found.iter().any(|_| true));
    let unpinned = w.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7");
    let found = problems(&unpinned);
    assert!(found.iter().any(|_| true));
}

#[test]
fn page_documents_archives() {
    let p = read("docs/c-api.md");
    for t in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-phys-stats/releases",
        "ricemath-phys-stats-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(p.contains(t), "missing {t}");
    }
}

#[test]
fn matrix_has_ten_entries_with_levels() {
    let w = read(".github/workflows/c-release.yml");
    let matrix = w.split("    runs-on:").next().unwrap();
    assert_eq!(matrix.matches("- target:").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    assert!(matrix.contains("aarch64-pc-windows-msvc") && matrix.contains("windows-11-arm"));
    for lv in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(matrix.matches(&format!("level: {lv}")).count(), 2);
        assert!(matrix.contains(&format!("\"-C target-cpu={lv} -C target-feature=-fma\"")));
    }
    assert_eq!(matrix.matches("target-feature=-fma").count(), 4);
    assert!(!w.contains("target-cpu=native"));
}

#[test]
fn release_counts_ten_archives_and_windows_picks_the_architecture() {
    let w = read(".github/workflows/c-release.yml");
    assert!(w.contains("-eq 10") && !w.contains("-eq 5"));
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("RICEMATH_PHYS_STATS_LIB") && w.contains("test_replay.py"));
    assert!(w.contains("c-archive-${{ matrix.target }}-${{ matrix.level }}"));
}

#[test]
fn page_has_archive_table_with_normal_archive_first() {
    let p = read("docs/c-api.md");
    let table = p.split("## Prebuilt archives").nth(1).unwrap();
    let first = table
        .find("| `ricemath-phys-stats-capi-<version>-<target>`")
        .expect("normal row");
    let v3 = table.find("-<level>`").expect("level row");
    assert!(first < v3);
    assert!(table.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}

#[test]
fn cpu_program_answers_by_exit_code() {
    // rustc links with the system C compiler on Unix.
    #[cfg(unix)]
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let dir = std::env::temp_dir().join("c-archives-cpu-test");
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("cpu");
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/c-archives/cpu.rs");
    let ok = std::process::Command::new("rustc")
        .args(["-O", "--edition", "2021"])
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap();
    assert!(ok.success());
    let code = |l: &str| {
        std::process::Command::new(&exe)
            .arg(l)
            .status()
            .unwrap()
            .code()
    };
    if cfg!(target_arch = "x86_64") {
        assert_eq!(code("baseline"), Some(0));
        assert_eq!(code("bogus"), Some(2));
    } else {
        assert_eq!(code("baseline"), Some(2));
    }
}
