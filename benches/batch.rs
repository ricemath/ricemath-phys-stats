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
        let rows: Vec<_> = doc
            .lines()
            .filter(|line| line.starts_with("| onoff_profile_b_batch |"))
            .collect();
        assert_eq!(rows.len(), 6);
        for typ in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let mut found = 0;
                for row in &rows {
                    let cells: Vec<_> = row.split('|').map(str::trim).collect();
                    let [
                        "",
                        "onoff_profile_b_batch",
                        t,
                        n,
                        scalar,
                        batch,
                        simd,
                        kernel,
                        "",
                    ] = cells.as_slice()
                    else {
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

    #[cfg(feature = "simd")]
    #[test]
    fn benchmark_paths_preserve_scalar_bits() -> Result<(), String> {
        if ricemath_phys_stats::batch_kernel() == "scalar" {
            assert!(super::timing::run().is_err());
            return Ok(());
        }
        super::timing::run()
    }

    #[test]
    fn readme_explains_simd_and_equal_bits() -> Result<(), std::io::Error> {
        // Given the README, when read, then the feature syntax and equal-bit promise are present.
        let readme = std::fs::read_to_string("README.md")?;
        assert!(readme.contains("features = [\"simd\"]"));
        assert!(readme.contains("same bits"));
        assert!(readme.contains("docs/benchmarks.md"));
        let kernel_doc = readme
            .split("### `batch_kernel`")
            .nth(1)
            .and_then(|section| section.split("## Release notes").next())
            .ok_or_else(|| std::io::Error::other("missing batch_kernel documentation"))?;
        for name in ["scalar", "avx2", "neon"] {
            assert!(kernel_doc.contains(name), "missing kernel name: {name}");
        }
        Ok(())
    }
}

#[cfg(feature = "simd")]
mod timing {
    use core::hint::black_box;
    use core::time::Duration;
    use ricemath_phys_stats::{
        Error, Float, batch::testing::force_scalar_kernel, batch_kernel, onoff_profile_b,
        onoff_profile_b_batch,
    };
    use std::io::Write;
    use std::time::Instant;

    fn measure(mut call: impl FnMut() -> Result<(), String>, size: u32) -> Result<f64, String> {
        call()?;
        let mut samples = [0.0_f64; 7];
        for sample in &mut samples {
            let start = Instant::now();
            let mut repeats = 0_u32;
            loop {
                call()?;
                repeats += 1;
                if start.elapsed() >= Duration::from_millis(15) {
                    break;
                }
            }
            *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(repeats) / f64::from(size);
        }
        samples.sort_by(f64::total_cmp);
        let [_, _, _, median, _, _, _] = samples;
        Ok(median)
    }

    fn row<T: Float>(writer: &mut impl Write, typ: &str, size: u32) -> Result<(), String> {
        let len = usize::try_from(size).map_err(|e| e.to_string())?;
        let on: Vec<_> = (0..size).map(|i| 10 + i % 101).collect();
        let off: Vec<_> = (0..size).map(|i| 20 + i % 79).collect();
        let tau: Vec<_> = (0..size)
            .map(|i| T::from_f64(0.5) + T::from_u32(i % 11))
            .collect();
        let signal: Vec<_> = (0..size).map(|i| T::from_u32(i % 37)).collect();
        let mut output = vec![Ok(T::ZERO); len];
        let scalar = measure(
            || {
                for ((((n, m), t), s), dst) in black_box(on.as_slice())
                    .iter()
                    .zip(black_box(off.as_slice()))
                    .zip(black_box(tau.as_slice()))
                    .zip(black_box(signal.as_slice()))
                    .zip(&mut output)
                {
                    *dst = onoff_profile_b(*n, *m, *t, *s);
                }
                black_box(&output);
                Ok(())
            },
            size,
        )?;
        let expected = output.clone();
        let mut times = [0.0; 2];
        for (force, time) in [true, false].into_iter().zip(&mut times) {
            force_scalar_kernel(force);
            *time = measure(
                || {
                    onoff_profile_b_batch(
                        black_box(&on),
                        black_box(&off),
                        black_box(&tau),
                        black_box(&signal),
                        black_box(&mut output),
                    )
                    .map_err(|e| e.to_string())?;
                    black_box(&output);
                    Ok(())
                },
                size,
            )?;
            for (want, got) in expected.iter().zip(&output) {
                let bits = |value: &Result<T, Error>| value.map(|x| x.to_f64().to_bits());
                if bits(want) != bits(got) {
                    return Err("kernel results differ".into());
                }
            }
        }
        let [batch, simd] = times;
        writeln!(writer, "| onoff_profile_b_batch | {typ} | {size} | {scalar:.2} | {batch:.2} | {simd:.2} | {} |", batch_kernel())
            .map_err(|e| e.to_string())
    }

    pub(super) fn run() -> Result<(), String> {
        force_scalar_kernel(false);
        if batch_kernel() == "scalar" {
            return Err("no SIMD kernel is available on this processor".into());
        }
        let mut writer = std::io::stdout().lock();
        writeln!(writer, "| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) | Kernel |\n|---|---|---|---|---|---|---|")
            .map_err(|e| e.to_string())?;
        for size in [64, 1000, 100_000] {
            row::<f32>(&mut writer, "f32", size)?;
            row::<f64>(&mut writer, "f64", size)?;
        }
        Ok(())
    }
}

#[cfg(all(not(test), feature = "simd"))]
fn main() -> Result<(), String> {
    timing::run()
}

#[cfg(all(not(test), not(feature = "simd")))]
fn main() -> Result<(), String> {
    Err("build with the simd feature; see docs/benchmarks.md".into())
}
