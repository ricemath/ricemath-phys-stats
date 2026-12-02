//! Executable README and guide examples, with checks against the published Markdown.

#[test]
fn guide_pages_have_sections_and_matching_executable_blocks() {
    // Given guide pages, when checked, then each Rust block matches its executable test.
    let guides = [
        (
            include_str!("../docs/guide/gaussian-p-values-and-significances.md"),
            "gaussian_p_values_and_significances_block_1",
        ),
        (
            include_str!("../docs/guide/poisson-probabilities-and-confidence-limits.md"),
            "poisson_probabilities_and_confidence_limits_block_1",
        ),
        (
            include_str!("../docs/guide/asimov-discovery-and-exclusion-significance.md"),
            "asimov_discovery_and_exclusion_significance_block_1",
        ),
        (
            include_str!("../docs/guide/observed-count-significance.md"),
            "observed_count_significance_block_1",
        ),
    ];
    let source = include_str!("doc_examples.rs");
    for (page, test_name) in guides {
        assert!(page.lines().count() <= 70, "{test_name}: page too long");
        for heading in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(heading), "{test_name}: missing {heading}");
        }
        assert_eq!(page.matches("```rust\n").count(), 1);
        let (_, block) = page.split_once("```rust\n").unwrap_or_default();
        let (body, _) = block.split_once("```").unwrap_or_default();
        assert!(!body.is_empty());
        let (_, test) = source
            .split_once(&format!("fn {test_name}()"))
            .unwrap_or_default();
        let (_, test) = test.split_once('{').unwrap_or_default();
        let (test, _) = test.split_once("\n}").unwrap_or_default();
        let compact = |text: &str| text.split_whitespace().collect::<String>();
        assert_eq!(compact(body), compact(test), "{test_name}: block drift");
    }
}

#[test]
fn readme_block_1() -> Result<(), ricemath_phys_stats::Error> {
    use ricemath_phys_stats::{Error, discovery_p_value, normal_sf, upper_limit};

    let [p, z] = discovery_p_value(10, 3.2_f64)?;
    assert!(p > 0.0 && p < 1.0);
    assert!(z > 0.0);
    let recovered = normal_sf(z)?;
    assert!((recovered - p).abs() <= 32.0 * f64::EPSILON * p);
    let limit = upper_limit(0, 0.9_f64)?;
    assert!(limit > 0.0);
    Ok::<(), Error>(())
}

#[test]
fn readme_lists_every_root_function_in_ordered_sections() {
    // Given root re-exports, when the README is read, then every function has an index row.
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "## What you can compute",
        "## Install and compute a discovery significance",
        "## Find a function",
        "## Handle errors and choose a float type",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        let (_, rest) = remaining.split_once(heading).unwrap_or_default();
        assert!(!rest.is_empty(), "missing or misplaced heading: {heading}");
        remaining = rest;
    }
    for line in include_str!("../src/lib.rs").lines() {
        if line.starts_with("pub use ") && !line.contains("error::") {
            if let Some((_, names)) = line.split_once('{') {
                for name in names.trim_end_matches("};").split(',').map(str::trim) {
                    assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
                }
            }
        }
    }
    // Given the README block, its test must retain the same statements as the published example.
    let (_, blocks) = readme.split_once("```rust\n").unwrap_or_default();
    let (body, _) = blocks.split_once("```").unwrap_or_default();
    assert_ne!(body, "");
    let test_source = include_str!("doc_examples.rs");
    let (_, example) = test_source
        .split_once("fn readme_block_1()")
        .unwrap_or_default();
    let (example, _) = example.split_once("\n}").unwrap_or_default();
    for line in body.lines().filter(|line| !line.is_empty()) {
        assert!(example.lines().any(|test_line| test_line.trim() == line));
    }
    assert_eq!(readme.matches("```rust\n").count(), 1);
}

fn quoted_values(text: &str) -> impl Iterator<Item = &str> {
    text.split('"').skip(1).step_by(2)
}

#[test]
fn package_and_repository_metadata_fit_search_limits() {
    // Given package metadata, when indexed, then descriptions and search terms fit the limits.
    assert!(env!("CARGO_PKG_DESCRIPTION").chars().count() <= 200);
    let cargo = include_str!("../Cargo.toml");
    let keyword_line = cargo.lines().find(|line| line.starts_with("keywords ="));
    let keywords: Vec<_> = quoted_values(keyword_line.unwrap_or_default()).collect();
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    assert!(keywords.iter().all(|word| *word == word.to_lowercase()));
    let category_line = cargo.lines().find(|line| line.starts_with("categories ="));
    let categories: Vec<_> = quoted_values(category_line.unwrap_or_default()).collect();
    assert_ne!(categories, Vec::<&str>::new());
    assert!(
        categories
            .iter()
            .all(|category| matches!(*category, "science" | "mathematics" | "no-std"))
    );
    let metadata = include_str!("../docs/metadata.toml");
    let description = metadata.lines().next().unwrap_or_default();
    let description = quoted_values(description).next().unwrap_or_default();
    assert!(!description.is_empty() && description.chars().count() <= 350);
    let (_, topics) = metadata.split_once("topics = [").unwrap_or_default();
    let (topics, _) = topics.split_once(']').unwrap_or_default();
    let topics: Vec<_> = quoted_values(topics).collect();
    assert!(!topics.is_empty() && topics.len() <= 20);
    assert!(topics.iter().all(|topic| {
        !topic.is_empty()
            && topic
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }));
    let (_, phrases) = metadata
        .split_once("search_phrases = [")
        .unwrap_or_default();
    let (phrases, _) = phrases.split_once(']').unwrap_or_default();
    let phrases: Vec<_> = quoted_values(phrases).collect();
    assert!((10..=20).contains(&phrases.len()));
    assert!(phrases.iter().all(|phrase| !phrase.is_empty()));
}
