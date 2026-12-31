//! Checks worked example code and printed results against the library.

use ricemath_phys_stats::{cls_upper_limit, li_ma_z, normal_sf};

#[test]
fn worked_examples_have_matching_code_and_results() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        eprintln!("docs/pages is absent in unpacked crate; skipping page check");
        return Ok(());
    }
    let page_path = folder.join("examples.md");
    let page = std::fs::read_to_string(&page_path)?;
    let examples = [
        (
            "Check a high event count",
            "normal_sf(3.0_f64)",
            "stats.normal_sf(3.0)",
            format!("{:.6}", normal_sf(3.0_f64)?),
        ),
        (
            "Compare signal and control counts",
            "li_ma_z(15, 40, 0.25_f64)",
            "stats.li_ma_z(15, 40, 0.25)",
            format!("{:.4}", li_ma_z(15, 40, 0.25_f64)?),
        ),
        (
            "Set an upper signal limit",
            "cls_upper_limit(3, 2.0_f64, 0.9)",
            "stats.cls_upper_limit(3, 2.0, 0.9)",
            format!("{:.4}", cls_upper_limit(3, 2.0_f64, 0.9)?),
        ),
    ];
    for (heading, rust_call, python_call, output) in examples {
        let section = page
            .split_once(&format!("## {heading}"))
            .map(|(_, rest)| rest.split("\n## ").next().unwrap_or_default())
            .unwrap_or_default();
        assert!(!section.is_empty(), "missing example: {heading}");
        assert!(section.contains("```rust\n") && section.contains("```python\n"));
        assert!(section.contains(rust_call), "{heading}: Rust call missing");
        assert!(
            section.contains(python_call),
            "{heading}: Python call missing"
        );
        assert!(
            section.contains(&format!("```text\n{output}\n```")),
            "{heading}: expected output {output}"
        );
        assert!(
            section
                .lines()
                .filter(|line| !line.trim().is_empty())
                .count()
                >= 8
        );
    }
    assert_eq!(page.matches("## ").count(), 3);
    Ok(())
}
