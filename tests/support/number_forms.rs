//! Names emitted by the number-form generator, for readers of the plain API.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub(crate) fn generated_names() -> BTreeSet<String> {
    // Generated forms follow their plain functions in documentation and language bindings.
    fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated"))
        .into_iter()
        .flatten()
        .filter_map(|entry| fs::read_to_string(entry.ok()?.path()).ok())
        .flat_map(|text| {
            text.lines()
                .filter_map(|line| line.strip_prefix("pub fn "))
                .filter_map(|tail| tail.split_once('(').map(|(name, _)| name.to_owned()))
                .collect::<Vec<_>>()
        })
        .collect()
}
