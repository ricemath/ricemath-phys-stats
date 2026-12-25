//! Platform workflows must use the local template and replay this library's fixtures.

use std::fs;
use std::path::Path;

fn workflow(name: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".github/workflows").is_dir() {
        eprintln!("SKIP: workflow files are absent from the packaged crate");
        return None;
    }
    Some(fs::read_to_string(root.join(".github/workflows").join(name)).unwrap())
}

#[test]
fn given_all_workflows_when_read_then_no_remote_workflow_or_retired_target_is_used() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let Ok(entries) = fs::read_dir(root) else {
        eprintln!("SKIP: workflow files are absent from the packaged crate");
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if !matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("yml" | "yaml")
        ) {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            let line = line.trim_start().trim_start_matches("- ");
            if line.starts_with("uses:") {
                assert!(
                    !line.contains("/.github/workflows/"),
                    "{}: {line}",
                    path.display()
                );
            }
        }
        for forbidden in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(forbidden), "{}: {forbidden}", path.display());
        }
    }
}

#[test]
fn given_platform_workflows_when_read_then_they_use_local_jobs_and_portable_runners() {
    for name in ["release-ci.yml", "wheels.yml", "c-release.yml", "nuget.yml"] {
        let Some(text) = workflow(name) else { return };
        for line in text.lines() {
            if line.trim_start().starts_with("uses:") || line.trim_start().starts_with("- uses:") {
                assert!(!line.contains("/.github/workflows/"), "{name}: {line}");
                let (_, pin) = line.split_once('@').unwrap();
                let hash = pin.split_whitespace().next().unwrap();
                assert_eq!(hash.len(), 40, "{name}: {line}");
                assert!(hash.bytes().all(|byte| byte.is_ascii_hexdigit()));
            }
        }
        for retired in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(retired), "{name}: {retired}");
        }
        assert!(text.contains("LIB_CAPI_PACKAGE: ricemath-phys-stats-capi"));
        assert!(text.contains("GIT_CONFIG_KEY_0: core.autocrlf"));
        assert!(!text.contains("ricemath-roots"));
    }
}

#[test]
fn given_wheel_images_when_built_then_all_platforms_replay_the_own_fixtures() {
    let Some(text) = workflow("wheels.yml") else {
        return;
    };
    for image in [
        "manylinux2014_x86_64",
        "manylinux2014_aarch64",
        "manylinux2014_i686",
        "musllinux_1_2_x86_64",
        "musllinux_1_2_aarch64",
    ] {
        assert!(text.contains(image), "{image}");
    }
    for runner in [
        "macos-15-intel",
        "macos-15",
        "windows-2025",
        "windows-11-arm",
    ] {
        assert!(text.contains(runner), "{runner}");
    }
    assert!(text.contains("export RUSTUP_TOOLCHAIN=stable"));
    assert!(text.contains("RUSTUP_TOOLCHAIN: stable"));
    assert_eq!(text.matches("python/tests/test_replay.py").count(), 2);
    assert_eq!(text.matches("python/tests/test_pyo3_wheel.py").count(), 2);
    assert_eq!(text.matches("RICEMATH_PHYS_STATS_RESULTS=").count(), 3);
    assert!(!text.contains("catalog"));
    assert!(text.contains("LIB_REPLAY_EXAMPLE: fixture_results"));
    assert!(text.contains("name: publish pyrmathphysstats to PyPI"));
    assert!(text.contains("url: https://pypi.org/p/pyrmathphysstats"));
    assert_eq!(text.matches("id-token: write").count(), 1);
}

#[test]
fn given_maven_workflow_when_read_then_only_version_tags_publish_pinned_local_jobs() {
    let Some(text) = workflow("maven.yml") else {
        return;
    };
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(
        text.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(text.contains("environment: maven-central"));
    assert!(text.contains("needs: replay"));
    assert!(text.contains("Maven Central secrets are not set"));
    assert!(text.contains("already on Maven Central"));
    for line in text.lines().filter(|line| line.contains("uses:")) {
        assert!(!line.contains("/.github/workflows/"));
        assert!(!line.contains("uses: ricemath/"));
        let (_, pin) = line.split_once('@').unwrap();
        let hash = pin.split_whitespace().next().unwrap();
        assert_eq!(hash.len(), 40);
        assert!(hash.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }
    let c = workflow("c-release.yml").unwrap();
    for line in c
        .lines()
        .filter(|line| line.contains("- target:") || line.contains("os:"))
        // The Windows on ARM64 archive is C-only; the Maven jar has no such library.
        .filter(|line| {
            !line.contains("aarch64-pc-windows-msvc") && !line.contains("windows-11-arm")
        })
    {
        assert!(text.contains(line.trim()), "Missing C matrix entry: {line}");
    }
    assert!(text.contains("com.ricemath.physstats.BindingTest"));
    assert!(text.contains("com.ricemath.physstats.LoaderTest --bundled"));
    assert!(!text.contains("-Dricemath.phys-stats.lib="));
}

#[test]
fn given_extra_jobs_when_read_then_artifacts_start_with_extra_and_publish_takes_only_wheels() {
    let Some(text) = workflow("wheels.yml") else {
        return;
    };
    assert!(text.contains("\n  sdist:"));
    assert!(text.contains("\n  freethreaded:"));
    assert!(text.contains("name: extra-sdist"));
    assert!(text.contains("name: extra-freethreaded-${{ matrix.python }}-${{ matrix.os }}"));
    assert!(text.contains("--no-default-features --features free-threaded"));
    assert!(text.contains("pattern: wheels-*"));
    assert!(text.contains("needs: wheels\n"));
    assert_eq!(text.matches("name: wheels-").count(), 1);
}
