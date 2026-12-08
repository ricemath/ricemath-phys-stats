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
        .map(|(start, _)| start)
        .unwrap_or_else(|| panic!("missing heading: {heading}"))
}

#[test]
fn readme_starts_with_the_crate_name() {
    // Given the README, when its first line is read, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-phys-stats"));
    // Then the next paragraph describes what the crate calculates.
    let intro = README.lines().skip(1).find(|line| !line.trim().is_empty());
    assert!(intro.is_some_and(|line| !line.starts_with('#') && line.contains("calculates")));
}

#[test]
fn readme_sections_come_in_order() {
    // Given the README, when the headings are found, then Install, Example and Citations come in order.
    let install = position("## Install");
    let example = position("## Example");
    let citations = position("## Citations and licence");
    assert!(install < example && example < citations);
    assert!(README.contains("cargo add ricemath-phys-stats"));
    assert!(README[install..example].contains("cargo add ricemath-phys-stats"));
    if README.lines().any(|line| line == "## Other languages") {
        assert!(example < position("## Other languages"));
    }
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
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

#[test]
fn readme_lists_each_language_with_status_and_document() {
    // Given the README, when Other languages is read, then each language has a header, a status and a link.
    let tail = &README[position("## Other languages")..position("## Citations and licence")];
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut last = 0;
    for (header, document) in languages {
        let start = position(header);
        assert!(start > last, "{header} is out of order");
        last = start;
        let section = &README[start..];
        let section = section[header.len()..]
            .split("\n#")
            .next()
            .unwrap_or_default();
        assert!(tail.contains(header));
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "{header}: no status"
        );
        assert!(
            section.contains(&format!("]({document})")),
            "{header}: no link to {document}"
        );
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/").to_string() + document;
        assert!(
            std::path::Path::new(&path).is_file(),
            "{document} does not exist"
        );
    }
}
