//! The README is the crates.io page: it starts with the crate name and has no repository-work text.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> usize {
    README
        .lines()
        .scan(0usize, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| *line == heading)
        .map_or_else(|| panic!("missing heading: {heading}"), |(start, _)| start)
}

#[test]
fn readme_tables_have_at_most_three_columns() {
    // Given the README, when its tables are listed, then none has four or more columns.
    for line in README.lines().map(str::trim) {
        if line.starts_with('|') {
            let pipes = line.matches('|').count() - line.matches("\\|").count();
            assert!(pipes <= 4, "table is too wide: {line}");
        }
    }
}

#[test]
fn readme_rust_code_lines_fit_the_crates_io_column() {
    // Given the Rust blocks of the README, when their lines are measured, then none is above 72.
    let mut language = None;
    let mut measured = 0;
    for line in README.lines() {
        if let Some(rest) = line.trim_start().strip_prefix("```") {
            language = match language {
                Some(_) => None,
                None => Some(rest),
            };
        } else if language == Some("rust") {
            measured += 1;
            assert!(line.chars().count() <= 72, "code line is too long: {line}");
        }
    }
    assert!(measured > 0, "no Rust code was measured");
}

#[test]
fn readme_starts_with_the_crate_name() {
    // Given the README, when its first line is read, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-phys-stats"));
    // Then the Languages line comes next, and a plain description comes before Install.
    let mut lines = README
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty());
    assert!(
        lines
            .next()
            .is_some_and(|line| line.starts_with("**Languages:**"))
    );
    let description = lines.next();
    assert!(description.is_some_and(|line| !line.starts_with('#') && line.contains("count")));
    assert!(README.find("**Languages:**") < README.find("## Install"));
}

#[test]
fn readme_sections_come_in_order() {
    // Given the README, when the headings are found, then they come in the order of the page plan.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let start = position(heading);
        assert!(start > last, "{heading} is out of order");
        last = start;
    }
    assert!(
        README[position("## Install")..position("## Quick start")]
            .contains("cargo add ricemath-phys-stats")
    );
    assert!(README.contains("ricemath-phys-stats = \"0.1\""));
    // Then the footer ends the page with the page-check line.
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(README.contains("justanyone.com"));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no factory, branch, publish-state or owner text occurs.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
        "not yet published",
        "## Other languages",
        "fixture",
        "PLAN.md",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

#[test]
fn readme_has_no_registry_absence_claims() {
    // Given the user page, when registry status wording is searched, then no absent-package claim remains.
    let lower = README.to_ascii_lowercase();
    for registry in ["nuget", "maven central", "npm", "cpan", "pypi", "crates.io"] {
        for phrase in ["not on ", "not yet on ", "not in ", "not yet in "] {
            assert!(
                !lower.contains(&format!("{phrase}{registry}")),
                "README claims a package is absent from {registry}"
            );
        }
    }
}

#[test]
fn readme_has_release_notes_with_dates_and_a_link_to_the_changelog() {
    // Given the README, when the release notes are read, then each release has a date, newest first.
    let notes = &README[position("## Release notes")..position("## Help")];
    let newest = notes.find("### Rust 0.1.2 (2026-12-14)");
    let oldest = notes.find("### Rust 0.1.0 (2026-12-08)");
    assert!(newest.is_some() && oldest.is_some() && newest < oldest);
    assert!(notes.contains("/blob/main/CHANGELOG.md"));
}

/// The text of a joined file: `tools/parts.py --show` makes it, so a fresh clone needs no earlier write.
fn joined_text(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(out.status.success(), "{name}: tools/parts.py --show failed");
    String::from_utf8(out.stdout).expect("utf-8 text")
}

#[test]
fn readme_sources_do_not_claim_a_read_source() {
    // Given the README, when the sources are read, then it links to PROVENANCE.md and says none was read.
    let sources = &README[position("## Sources")..position("## Release notes")];
    assert!(sources.contains("/blob/main/PROVENANCE.md"));
    assert!(sources.contains("did not read"));
    let provenance = joined_text("PROVENANCE.md");
    assert!(provenance.contains("| Source | Spec | Read |"));
}
