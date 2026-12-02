//! Executable README examples and checks that its function index follows the public API.

use ricemath_phys_stats::{Error, discovery_p_value, normal_sf, upper_limit};

#[test]
fn readme_block_1() -> Result<(), Error> {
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
    assert!(!body.is_empty());
    let test_source = include_str!("doc_examples.rs");
    let (_, example) = test_source.split_once("fn readme_block_1()").unwrap_or_default();
    let (example, _) = example.split_once("\n}").unwrap_or_default();
    for line in body.lines().filter(|line| !line.is_empty()) {
        assert!(example.lines().any(|test_line| test_line.trim() == line));
    }
    assert_eq!(readme.matches("```rust\n").count(), 1);
}
