//! Given `.github/workflows/c-release.yml` and `docs/c-api.md`, when they are read,
//! then the workflow keeps its release rules and the page documents the archives.
#![cfg(test)]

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
