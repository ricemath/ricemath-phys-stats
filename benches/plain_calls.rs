//! Dependency-free scalar timings; build commands are in docs/benchmarks.md.

use core::hint::black_box;
use core::time::Duration;
use ricemath_phys_stats::{Float, asimov_discovery_z, normal_sf, poisson_sf};
use std::io::Write;
use std::time::Instant;

fn measure<T>(mut call: impl FnMut() -> T) -> f64 {
    let mut samples = [0.0_f64; 7];
    for sample in &mut samples {
        let start = Instant::now();
        let mut calls = 0_u32;
        loop {
            for _ in 0..256 {
                black_box(call());
            }
            calls += 256;
            if start.elapsed() >= Duration::from_millis(15) {
                break;
            }
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(calls);
    }
    samples.sort_by(f64::total_cmp);
    let [_, _, _, median, _, _, _] = samples;
    median
}

fn rows<T: Float>(typ: &str, out: &mut impl Write) -> std::io::Result<()> {
    let normal = measure(|| normal_sf(black_box(T::from_f64(2.5))));
    let poisson = measure(|| poisson_sf(black_box(10), black_box(T::from_f64(3.2))));
    let asimov = measure(|| asimov_discovery_z(black_box(T::from(5)), black_box(T::from(10))));
    for (name, ns) in [
        ("normal_sf", normal),
        ("poisson_sf", poisson),
        ("asimov_discovery_z", asimov),
    ] {
        writeln!(out, "| {name} | {typ} | {ns:.2} |")?;
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    rows::<f64>("f64", &mut out)?;
    rows::<f32>("f32", &mut out)
}

#[test]
fn plain_benchmark_has_six_positive_timings() -> Result<(), Box<dyn core::error::Error>> {
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    for name in ["normal_sf", "poisson_sf", "asimov_discovery_z"] {
        for typ in ["f32", "f64"] {
            let prefix = format!("| {name} | {typ} |");
            let row = doc
                .lines()
                .find(|s| s.starts_with(&prefix))
                .ok_or("missing plain timing")?;
            let ns: f64 = row
                .split('|')
                .nth(3)
                .ok_or("missing ns/call")?
                .trim()
                .parse()?;
            assert!(ns > 0.0 && ns.is_finite());
        }
    }
    Ok(())
}
