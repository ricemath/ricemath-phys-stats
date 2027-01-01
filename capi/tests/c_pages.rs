//! Given docs/c-api.md and the C library, when each example of the page is compiled and run,
//! then its output equals the text block that follows it on the page.
//! The test needs `cc` and the static library `target/release/libricemath_phys_stats_capi.a`
//! (the gate builds it first). Without them it skips, unless `RM_PAGES_STRICT` is set.
#![cfg(test)]

#[cfg(all(unix, not(target_env = "musl")))]
use core::fmt::Write as _;
use std::path::{Path, PathBuf};
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

/// One example of the page: its name, its C code, and the output that the page shows.
struct Block {
    name: String,
    code: String,
    want: String,
    program: bool,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Finds the C blocks that are followed by a text block, and the heading above each.
fn blocks(page: &str) -> Vec<Block> {
    let lines: Vec<&str> = page.lines().collect();
    let mut out = Vec::new();
    let mut name = String::new();
    let mut quick = false;
    let mut i = 0;
    while i < lines.len() {
        let line = lines.get(i).copied().unwrap_or_default();
        if let Some(head) = line.strip_prefix("### ") {
            name = head.trim_matches('`').to_string();
        }
        if line.starts_with("## ") {
            quick = line == "## Quick start" || line == "## Number types";
            if line == "## Number types" {
                name = "number_types".to_owned();
            }
        }
        let indent = if quick { "" } else { "  " };
        if line == format!("{indent}```c")
            && (quick || name.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
        {
            let take = |from: usize, close: &str| -> (Vec<&str>, usize) {
                let mut body = Vec::new();
                let mut j = from;
                while j < lines.len() && lines.get(j).copied() != Some(close) {
                    body.push(lines.get(j).copied().unwrap_or_default());
                    j += 1;
                }
                (body, j)
            };
            let close = format!("{indent}```");
            let (code, end) = take(i + 1, &close);
            if lines.get(end + 2).copied() == Some(format!("{indent}```text").as_str()) {
                let (want, _) = take(end + 3, &close);
                let strip = |l: &&str| l.strip_prefix(indent).unwrap_or(l).to_string();
                out.push(Block {
                    name: name.clone(),
                    code: code.iter().map(strip).collect::<Vec<_>>().join("\n"),
                    want: want.iter().map(strip).collect::<Vec<_>>().join("\n"),
                    program: quick,
                });
            }
            i = end;
        }
        i += 1;
    }
    out
}

#[cfg(all(unix, not(target_env = "musl")))]
/// Compiles a C file against the static library and returns what the program prints.
fn compile_and_run(dir: &Path, name: &str, source: &str, lib: &Path) -> Result<String, String> {
    let src = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    std::fs::write(&src, source).map_err(|e| e.to_string())?;
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&src)
        .arg(lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !build.status.success() {
        return Err(String::from_utf8_lossy(&build.stderr).to_string());
    }
    let run = Command::new(&exe).output().map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&run.stdout).trim_end().to_string())
}

#[test]
fn number_types_has_one_section_and_one_example_per_page() {
    for path in ["docs/c-api.md", "capi/README.md"] {
        let page = std::fs::read_to_string(root().join(path)).expect("C page readable");
        assert_eq!(
            page.lines()
                .filter(|line| *line == "## Number types")
                .count(),
            1,
            "{path}"
        );
        assert_eq!(
            blocks(&page)
                .iter()
                .filter(|block| block.name == "number_types")
                .count(),
            1,
            "{path}"
        );
    }
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn every_example_of_the_c_page_prints_what_the_page_shows() -> Result<(), String> {
    let page = std::fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())?;
    let found = blocks(&page);
    let programs: Vec<&Block> = found
        .iter()
        .filter(|b| b.program && b.name != "number_types")
        .collect();
    let calls: Vec<&Block> = found.iter().filter(|b| !b.program).collect();
    assert_eq!(programs.len(), 2, "two Quick start programs");
    assert_eq!(calls.len(), 30, "one example for each of the 30 functions");

    let lib = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| root().join("target"), PathBuf::from)
        .join("release/libricemath_phys_stats_capi.a");
    let have_cc = tool_present::tool_present("cc", "--version");
    if !(have_cc && lib.is_file()) {
        assert!(
            std::env::var_os("RM_PAGES_STRICT").is_none(),
            "cc or {} is missing",
            lib.display()
        );
        return Ok(());
    }
    let dir = std::env::temp_dir().join(format!("rm-c-pages-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    assert_eq!(found.iter().filter(|b| b.name == "number_types").count(), 1);
    for (i, b) in found.iter().filter(|b| b.program).enumerate() {
        let got = compile_and_run(&dir, &format!("quick{i}"), &b.code, &lib)?;
        assert_eq!(got, b.want, "Quick start program {i}");
    }

    let mut source = String::from(
        "#include \"ricemath_physstats.h\"\n#include <stdio.h>\n#include <stdint.h>\n",
    );
    for (i, b) in calls.iter().enumerate() {
        let _ = writeln!(source, "static void ex{i}(void)\n{{\n{}\n}}", b.code);
    }
    source.push_str("int main(void)\n{\n");
    for (i, b) in calls.iter().enumerate() {
        let _ = writeln!(source, "puts(\"@@{}\"); ex{i}();", b.name);
    }
    source.push_str("return 0;\n}\n");
    let got = compile_and_run(&dir, "functions", &source, &lib)?;
    let mut parts = got.split("@@").skip(1);
    for b in &calls {
        let part = parts.next().ok_or("fewer outputs than examples")?;
        let (name, body) = part.split_once('\n').unwrap_or((part, ""));
        assert_eq!(name, b.name);
        assert_eq!(
            body.trim_end(),
            b.want,
            "{}: the output differs from the page",
            b.name
        );
    }
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(())
}

#[test]
fn the_c_page_has_only_absolute_and_inside_links() -> Result<(), String> {
    let page = std::fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())?;
    for tail in page.split("](").skip(1) {
        let target = tail.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "link: {target}"
        );
    }
    Ok(())
}
