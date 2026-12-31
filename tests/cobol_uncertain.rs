//! COBOL -U calls: the generated copybook covers every propagate function of the C header, and
//! the example program (when `cobc` and the built C library exist) prints the output of the README.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

mod tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Names of the `_propagate` functions in the header, with the `_f32` marker kept.
fn header_names() -> Vec<String> {
    let text =
        fs::read_to_string(root().join("capi/include/ricemath_phys_stats_uncertain.h")).unwrap();
    text.lines()
        .filter_map(|l| {
            let l = l.strip_prefix("int32_t rm_phys_stats_")?;
            let (name, _) = l.split_once("_propagate(")?;
            Some(name.to_string())
        })
        .collect()
}

#[test]
fn every_propagate_function_has_a_cobol_paragraph_and_call() {
    let names = header_names();
    assert!(names.len() >= 50, "found {} functions", names.len());
    let calls = fs::read_to_string(root().join("cobol/copybooks/RMPHYS-UNCERTAIN.cpy")).unwrap();
    for name in &names {
        let call = format!("CALL \"rm_phys_stats_{name}_propagate\"");
        assert!(calls.contains(&call), "missing {call}");
        let base = name.strip_suffix("_f32").unwrap_or(name);
        let suffix = if base.len() == name.len() { "" } else { "-32" };
        let label = format!("RM-U-{}{suffix}.", base.replace('_', "-").to_uppercase());
        assert!(
            calls.contains(&format!("       {label}\n")),
            "missing paragraph {label}"
        );
    }
    assert!(calls.contains("CALL \"rm_phys_stats_note_text\""));
}

#[test]
fn arrays_go_by_reference_and_counts_by_value() {
    let calls = fs::read_to_string(root().join("cobol/copybooks/RMPHYS-UNCERTAIN.cpy")).unwrap();
    assert!(calls.contains("BY REFERENCE RM-U-VALUE-G BY REFERENCE RM-U-STD-DEV-G"));
    assert!(calls.contains("BY VALUE RM-U-N BY VALUE RM-U-N-OFF"));
    assert!(calls.contains("BY REFERENCE RM-U-CORR-G"));
}

#[test]
fn example_prints_the_readme_output() {
    let lib = root().join("target/release");
    if !tool_present::tool_present("cobc", "--version") {
        return;
    }
    if !lib.join("libricemath_phys_stats_capi.so").exists() {
        eprintln!("SKIP: the built C library is missing");
        return;
    }
    let out_dir = root().join("target/cobol");
    fs::create_dir_all(&out_dir).unwrap();
    let exe = out_dir.join("uncertain-test");
    let rpath = format!("-Wl,-rpath,{}", lib.display());
    let status = Command::new("cobc")
        .args(["-x", "-free", "-fstatic-call", "-I"])
        .arg(root().join("cobol/copybooks"))
        .arg(root().join("cobol/example/uncertain.cob"))
        .arg("-o")
        .arg(&exe)
        .arg("-L")
        .arg(&lib)
        .args(["-lricemath_phys_stats_capi", "-Q"])
        .arg(rpath)
        .status()
        .unwrap();
    assert!(status.success());
    let run = Command::new(&exe).output().unwrap();
    let got = String::from_utf8(run.stdout).unwrap();
    println!("{got}");
    let readme = fs::read_to_string(root().join("cobol/README.md")).unwrap();
    let marker = "<!-- expected output of cobol/example/uncertain.cob -->\n```text\n";
    let start = readme
        .find(marker)
        .expect("README has the expected-output block")
        + marker.len();
    let expected = &readme[start..start + readme[start..].find("```").unwrap()];
    assert_eq!(got, expected);
}
