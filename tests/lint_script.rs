//! Check language selection and failures with isolated tools and temporary repositories.
#![cfg(unix)]

use core::sync::atomic::{AtomicU32, Ordering};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;
use std::process::{Command, Output};

static NEXT: AtomicU32 = AtomicU32::new(0);

#[test]
fn gate_retains_excel_eslint_check() {
    let tools = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !tools.is_dir() {
        eprintln!("SKIP: tools/ is absent from the unpacked crate");
        return;
    }
    let gate = fs::read_to_string(tools.join("gate.sh")).unwrap();
    assert!(gate.lines().any(|line| {
        line.trim()
            == "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"
    }));
}

struct Repository(PathBuf);

impl Repository {
    fn new() -> Option<Self> {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools");
        if !source.is_dir() {
            eprintln!("SKIP: tools/ is absent from the unpacked crate");
            return None;
        }
        let script = fs::read(source.join("lint.sh")).unwrap();
        let root = std::env::temp_dir().join(format!(
            "physstats-lint-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        for folder in ["tools", "wasm", "php", "bin", "home"] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        fs::write(root.join("tools/lint.sh"), script).unwrap();
        fs::write(root.join("wasm/base.js"), "// base\n").unwrap();
        fs::write(root.join("php/base.php"), "<?php\n").unwrap();
        for tool in [
            "dirname", "mktemp", "git", "cut", "sort", "grep", "cat", "touch", "rm",
        ] {
            symlink(format!("/usr/bin/{tool}"), root.join("bin").join(tool)).unwrap();
        }
        let repo = Self(root);
        repo.git(&["init", "-q"]);
        repo.git(&["add", "."]);
        repo.git(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "initial",
        ]);
        repo.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        Some(repo)
    }

    fn git(&self, args: &[&str]) {
        let output = Command::new("/usr/bin/git")
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("HOME", self.0.join("home"))
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    fn node(&self, exit: u8) {
        let path = self.0.join("bin/node");
        fs::write(
            &path,
            format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> calls\nexit {exit}\n"),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new("/bin/sh")
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(&self.0)
            .env_clear()
            .env("HOME", self.0.join("home"))
            .env("PATH", self.0.join("bin"))
            .output()
            .unwrap()
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn clean_branch_selects_no_language() {
    let Some(repo) = Repository::new() else {
        return;
    };
    let output = repo.run(&[]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
}

#[test]
fn untracked_file_selects_only_its_language() {
    let Some(repo) = Repository::new() else {
        return;
    };
    repo.node(0);
    fs::write(repo.0.join("wasm/new.js"), "// new\n").unwrap();
    let output = repo.run(&[]);
    assert!(output.status.success(), "{output:?}");
    assert!(
        fs::read_to_string(repo.0.join("calls"))
            .unwrap()
            .contains("--check wasm/new.js")
    );
    let output = repo.run(&[]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "lint: wasm is done"
    );
}

#[test]
fn lint_finding_exits_one_and_names_language() {
    let Some(repo) = Repository::new() else {
        return;
    };
    repo.node(1);
    let output = repo.run(&["wasm"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("lint: wasm has findings")
    );
}

#[test]
fn missing_linter_fails_and_names_language() {
    let Some(repo) = Repository::new() else {
        return;
    };
    let output = repo.run(&["wasm"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("lint: wasm has findings")
    );
}

#[test]
fn committed_change_selects_only_its_language() {
    let Some(repo) = Repository::new() else {
        return;
    };
    fs::write(repo.0.join("wasm/base.js"), "// changed\n").unwrap();
    repo.git(&["add", "wasm/base.js"]);
    repo.git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.invalid",
        "commit",
        "-qm",
        "change",
    ]);
    repo.node(0);
    let output = repo.run(&[]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "lint: wasm is done"
    );
}

#[test]
fn tracked_working_change_selects_only_its_language() {
    let Some(repo) = Repository::new() else {
        return;
    };
    repo.node(0);
    fs::write(repo.0.join("wasm/base.js"), "// changed\n").unwrap();
    let output = repo.run(&[]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "lint: wasm is done"
    );
}

#[test]
fn all_languages_continue_after_a_finding() {
    let Some(repo) = Repository::new() else {
        return;
    };
    repo.node(1);
    let path = repo.0.join("bin/php");
    fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    let output = repo.run(&["--all"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("lint: wasm has findings"), "{stdout}");
    assert!(stdout.contains("lint: php is done"), "{stdout}");
}
