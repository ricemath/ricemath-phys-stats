//! Dependency-free batch timings. See docs/benchmarks.md for the build command.

#[cfg(test)]
mod tests {
    #[test]
    fn benchmark_table_has_three_paths_at_each_size() -> Result<(), Box<dyn core::error::Error>> {
        // Given the document, when rows are parsed, then each type and size has three timings.
        let doc = std::fs::read_to_string("docs/benchmarks.md")?;
        assert!(doc.contains("cargo build --offline --locked"));
        assert!(doc.contains("rustc --edition=2024"));
        assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) | Kernel |"));
        let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| onoff_profile_b_batch |")).collect();
        assert_eq!(rows.len(), 6);
        for typ in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let mut found = 0;
                for row in &rows {
                    let cells: Vec<_> = row.split('|').map(str::trim).collect();
                    let ["", "onoff_profile_b_batch", t, n, scalar, batch, simd, kernel, ""] = cells.as_slice() else {
                        return Err("invalid benchmark row".into());
                    };
                    if *t == typ && *n == size {
                        for value in [scalar, batch, simd] {
                            let ns = value.parse::<f64>()?;
                            assert!(ns.is_finite() && ns > 0.0);
                        }
                        assert!(["avx2", "neon"].contains(kernel));
                        found += 1;
                    }
                }
                assert_eq!(found, 1);
            }
        }
        Ok(())
    }

    #[test]
    fn readme_explains_simd_and_equal_bits() -> Result<(), std::io::Error> {
        // Given the README, when read, then the feature syntax and equal-bit promise are present.
        let readme = std::fs::read_to_string("README.md")?;
        assert!(readme.contains("features = [\"simd\"]"));
        assert!(readme.contains("same bits"));
        assert!(readme.contains("docs/benchmarks.md"));
        Ok(())
    }
}

fn main() {}
