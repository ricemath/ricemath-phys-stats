//! Given/When/Then checks for the public-function rustdoc gate.

use std::path::Path;
use std::process::{Command, Output};

fn check_source(source: &str) -> Option<Output> {
    let output = match Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; checker = runpy.run_path(sys.argv[1]); faults = checker['check_source'](sys.argv[2]); print('\\n'.join(faults)); sys.exit(bool(faults))",
        ])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py"))
        .arg(source)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return None;
        }
    };
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Some(output)
}

const SECTIONS: &str = "/// # Usage\n/// Call it.\n/// # Examples\n/// Example.\n/// # See also\n/// Related functions.\n";

#[test]
fn given_missing_sections_when_checked_then_each_is_reported() {
    let Some(output) = check_source("/// Summary.\npub fn missing() -> Result<(), Error> {}\n")
    else {
        return;
    };
    assert_eq!(output.status.code(), Some(1));
    let faults = String::from_utf8(output.stdout).unwrap();
    assert!(faults.contains("2: missing: missing # Usage, # Examples, # See also, # Errors"));
    for section in ["Usage", "Examples", "See also"] {
        let source = format!(
            "{}pub fn incomplete() {{}}",
            SECTIONS.replace(&format!("# {section}"), "Other")
        );
        let Some(output) = check_source(&source) else {
            return;
        };
        assert_eq!(output.status.code(), Some(1));
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains(&format!("# {section}"))
        );
    }
}

#[test]
fn given_result_return_when_checked_then_errors_is_required() {
    let source = format!(
        "{SECTIONS}#[must_use]\npub fn fallible<T>(\n x: T,\n)\n -> core::result::Result<T, Error> {{}}\n"
    );
    let Some(output) = check_source(&source) else {
        return;
    };
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("missing # Errors")
    );
    let array_source = format!("{SECTIONS}pub fn array(x: [u8; 4]) -> Result<(), Error> {{}}\n");
    let Some(array_output) = check_source(&array_source) else {
        return;
    };
    assert_eq!(array_output.status.code(), Some(1));
    assert!(
        String::from_utf8(array_output.stdout)
            .unwrap()
            .contains("missing # Errors")
    );
    let documented = source.replace(
        "#[must_use]",
        "/// # Errors\n/// Invalid input.\n#[must_use]",
    );
    let Some(output) = check_source(&documented) else {
        return;
    };
    assert!(output.status.success());
}

#[test]
fn given_complete_docs_and_attributes_when_checked_then_it_passes() {
    let source = format!(
        "{SECTIONS}#[cfg_attr(\n feature = \"std\",\n inline\n)]\npub const fn complete() -> u32 {{ 0 }}\n"
    );
    let Some(output) = check_source(&source) else {
        return;
    };
    assert!(output.status.success());
}

#[test]
fn given_comments_strings_and_private_items_when_checked_then_they_are_ignored() {
    let source = "// pub fn comment() {}\n/* pub fn block() {} */\nconst S: &str = r###\"\npub fn string() {}\n\"###;\nfn private() {}\npub(crate) fn internal() {}\n";
    let Some(output) = check_source(source) else {
        return;
    };
    assert!(output.status.success());
}

#[test]
fn given_example_headings_when_checked_then_they_do_not_count_as_sections() {
    let source =
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {}";
    let Some(output) = check_source(source) else {
        return;
    };
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn given_the_crate_when_checked_then_every_public_function_passes() {
    let output = match Command::new("python3")
        .arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
