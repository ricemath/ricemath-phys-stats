//! Assistant catalogue contracts through the public Python package.
use std::path::Path;
use std::process::Command;

fn check(arguments: &[&str]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .args(arguments)
        .current_dir(root)
        .env("PYTHONPATH", root.join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .expect("Python must run the assistant check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_function_and_bad_example_are_rejected() {
    check(&["tools/check_assistant.py", "pyrmathphysstats", "--self-test"]);
}

#[test]
fn questions_find_functions_and_examples_match() {
    check(&["tools/check_assistant.py", "pyrmathphysstats"]);
}

#[test]
fn package_resource_matches_documentation() {
    check(&[
        "-c",
        "import runpy; runpy.run_path('python/tests/test_assistant.py')['test_package_assistant_resource']()",
    ]);
}
