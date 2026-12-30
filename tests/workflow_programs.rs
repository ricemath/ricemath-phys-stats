//! Release workflows: each `$LIB_` name is defined, each tool that a job calls is installed
//! earlier in the same job. The files are read at run time; the crate file has no `.github/`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let Ok(entries) = fs::read_dir(&dir) else {
        eprintln!("SKIP: workflow files are absent from the packaged crate");
        return None;
    };
    let mut out = Vec::new();
    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) == Some("yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    Some(out)
}

/// Names of the form `LIB_X` that occur in `text` (not at the start of a longer word).
fn lib_names(text: &str) -> BTreeSet<String> {
    let bytes = text.as_bytes();
    let mut set = BTreeSet::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let word_before = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if !word_before && &bytes[i..i + 4] == b"LIB_" {
            let mut j = i + 4;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == b'_')
            {
                j += 1;
            }
            set.insert(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    set
}

/// The jobs of a workflow as (job name, text): a job starts at a line `  name:` under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_name =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_name {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn calls(text: &str, program: &str) -> Option<usize> {
    text.lines().position(|l| {
        !l.trim_start().starts_with('#')
            && !l.trim_start().starts_with("- name:")
            && l.split_whitespace().any(|w| w == program)
    })
}

#[test]
fn given_a_workflow_when_a_lib_name_is_used_then_it_is_defined() {
    let Some(all) = workflows() else { return };
    for (name, text) in &all {
        let used = lib_names(text);
        let defined: BTreeSet<String> = text
            .lines()
            .filter_map(|l| {
                let (key, _) = l.trim().split_once(':')?;
                (key.starts_with("LIB_") && !key.contains(' ')).then(|| key.to_string())
            })
            .collect();
        let missing: Vec<&String> = used.difference(&defined).collect();
        assert!(
            missing.is_empty(),
            "{name}: {missing:?} used but defined nowhere"
        );
    }
}

#[test]
fn given_a_job_with_cpanm_when_read_then_cpanm_and_perl5lib_are_set_up_first() {
    let Some(all) = workflows() else { return };
    for (name, text) in &all {
        for (job, body) in jobs(text) {
            let Some(use_at) = calls(&body, "cpanm") else {
                continue;
            };
            let lines: Vec<&str> = body.lines().collect();
            let setup = lines
                .iter()
                .position(|l| l.contains("apt-get install -y cpanminus"))
                .unwrap_or_else(|| panic!("{name}/{job}: cpanm is not installed"));
            assert!(
                setup < use_at,
                "{name}/{job}: cpanm is installed after its first call"
            );
            assert!(
                lines[..use_at]
                    .iter()
                    .any(|l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV")),
                "{name}/{job}: PERL5LIB is not put in GITHUB_ENV"
            );
        }
    }
}

#[test]
fn given_a_job_with_pytest_when_read_then_pytest_is_installed_in_the_job() {
    let Some(all) = workflows() else { return };
    for (name, text) in &all {
        for (job, body) in jobs(text) {
            if body.contains("-m pytest") || calls(&body, "pytest").is_some() {
                assert!(
                    body.contains("pip install") && body.contains("pytest"),
                    "{name}/{job}: pytest is not installed"
                );
            }
        }
    }
}

#[test]
fn given_a_job_with_java_tools_when_read_then_setup_java_comes_first() {
    let Some(all) = workflows() else { return };
    for (name, text) in &all {
        for (job, body) in jobs(text) {
            let first = ["javac", "java", "mvn"]
                .iter()
                .filter_map(|p| calls(&body, p))
                .min();
            let Some(first) = first else { continue };
            let setup = body
                .lines()
                .position(|l| l.contains("actions/setup-java@"))
                .unwrap_or_else(|| panic!("{name}/{job}: no setup-java step"));
            assert!(
                setup < first,
                "{name}/{job}: setup-java is after the first Java call"
            );
            assert!(
                !body.contains("JAVA_HOME_"),
                "{name}/{job}: a JAVA_HOME_ name is used"
            );
            assert!(
                !body.contains("ci_jdk"),
                "{name}/{job}: the Java search is used"
            );
        }
    }
}
