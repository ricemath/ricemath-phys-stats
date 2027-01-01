//! Names emitted by the number-form generator, for readers of the plain API.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn generated_name(line: &str) -> Option<&str> {
    let tail = line.strip_prefix("pub fn ")?;
    tail.split_once(['<', '(']).map(|(name, _)| name)
}

pub(crate) fn generated_names() -> BTreeSet<String> {
    // Generated forms follow their plain functions in documentation and language bindings.
    fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated"))
        .into_iter()
        .flatten()
        .filter_map(|entry| fs::read_to_string(entry.ok()?.path()).ok())
        .flat_map(|text| {
            text.lines()
                .filter_map(generated_name)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn given_generated_signatures_when_read_then_names_have_no_generic_bounds() {
    assert_eq!(
        generated_name("pub fn beta_cdf_u<T: Float>("),
        Some("beta_cdf_u")
    );
    assert_eq!(
        generated_name("pub fn beta_cdf_ratio("),
        Some("beta_cdf_ratio")
    );
    assert_eq!(generated_name("fn private_helper("), None);
}
