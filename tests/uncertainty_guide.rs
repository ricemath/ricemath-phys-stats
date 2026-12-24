//! The guide page "Numbers with an uncertainty": its Rust blocks run here and
//! their output must equal the output block on the page. The page order is checked too.

use core::fmt::Write;
use ricemath_phys_stats::poisson::{poisson_sf, poisson_sf_u};
use ricemath_phys_stats::uncertain::Measured;

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const SELF: &str = include_str!("uncertainty_guide.rs");

fn compact(text: &str) -> String {
    text.split_whitespace().collect()
}

/// The text between the n-th fence that opens with `open` and the next fence.
fn block<'a>(text: &'a str, open: &str, n: usize) -> &'a str {
    let (_, rest) = text
        .match_indices(open)
        .nth(n)
        .map(|(at, _)| text.split_at(at + open.len()))
        .unwrap_or_default();
    rest.split_once("```").map_or("", |(body, _)| body)
}

/// The code of the example, as it stands on the page. `out` takes what `println!` would print.
fn example_plain(out: &mut String) -> Result<(), core::fmt::Error> {
    // BEGIN plain
    let p = poisson_sf(10, 3.2_f64).unwrap();
    writeln!(out, "p = {p:.6}")?;
    // END plain
    Ok(())
}

fn example_uncertain(out: &mut String) -> Result<(), core::fmt::Error> {
    // BEGIN uncertain
    let mu = Measured::new(3.2_f64, 0.3).unwrap();
    let r = poisson_sf_u(10, mu).unwrap();
    writeln!(out, "p = {:.6} +/- {:.6}", r.value, r.std_dev)?;
    // END uncertain
    Ok(())
}

fn example_warning(out: &mut String) -> Result<(), core::fmt::Error> {
    // BEGIN warning
    let mu = Measured::new(0.1_f64, 0.1).unwrap();
    let r = poisson_sf_u(1, mu).unwrap();
    if let Some(w) = r.warning {
        writeln!(out, "warning: {w}")?;
    }
    // END warning
    Ok(())
}

/// The code between the BEGIN and END marks of one example, with `writeln!(out, ...)` as `println!(...)`.
fn code_of(name: &str) -> String {
    let begin = format!("// BEGIN {name}\n");
    let end = format!("    // END {name}");
    let (_, rest) = SELF.split_once(&begin).unwrap_or_default();
    let (body, _) = rest.split_once(&end).unwrap_or_default();
    body.replace("writeln!(out, ", "println!(")
        .replace(")?;", ");")
}

#[test]
fn the_rust_blocks_on_the_page_are_the_tested_code_and_print_the_page_output() {
    // Given each Rust example on the page, when the gate runs it, then its output is the output on the page.
    let mut plain = String::new();
    let mut uncertain = String::new();
    let mut warning = String::new();
    assert!(example_plain(&mut plain).is_ok());
    assert!(example_uncertain(&mut uncertain).is_ok());
    assert!(example_warning(&mut warning).is_ok());
    eprintln!("[{plain}][{uncertain}][{warning}]");
    for (n, name, out) in [
        (0, "plain", &plain),
        (1, "uncertain", &uncertain),
        (2, "warning", &warning),
    ] {
        assert_eq!(
            compact(block(PAGE, "```rust\n", n)),
            compact(&code_of(name)),
            "{name}: code drift"
        );
        assert_eq!(block(PAGE, "```text\n", n), out, "{name}: output drift");
    }
}

#[test]
fn the_uncertain_value_has_the_bits_of_the_plain_value() {
    // Given the example inputs, when both calls run, then the values are bit for bit equal.
    let plain = poisson_sf(10, 3.2_f64).unwrap();
    let uncertain = poisson_sf_u(10, Measured::new(3.2_f64, 0.3).unwrap()).unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
}

#[test]
fn the_page_puts_the_plain_call_first_and_has_the_required_sections() {
    // Given the page, when its headings are read, then the second section says nothing changes
    // without uncertainty, and the plain block comes before the uncertain block.
    let headings: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(headings.get(1), Some(&"## Without uncertainty nothing changes"));
    assert!(PAGE.find("poisson_sf(10").unwrap_or(usize::MAX) < PAGE.find("poisson_sf_u(").unwrap_or(0));
    for needed in [
        "std_dev",
        "near_limit",
        "unavailable",
        "correlat",
        "first order",
        "independent",
    ] {
        assert!(PAGE.contains(needed), "the page lacks {needed}");
    }
}
