Release synchronization: the base still has version 0.1.1 and the root publication guard.
Apply only the requested release metadata, version checks, and release-note edits.
Preserve historical versions and publication guards in other manifests.
Validate the exact diff, then run the repository gate without publishing.
Applied requested edits and reviewed the diff; initial version assertion failed as expected, and release assertions now pass. Full gate is running; prerequisite, release metadata, version consistency, fixture, spec, page, and format checks passed.
Exact comparison against the original base passes for all 25 release files; the only additional file is the required worker note. The gate continues through C lint; focused Go version tests are running.
Focused Go version and changelog tests pass (0.004 s). Exact comparison initially hit shortened git-show output; use git cat-file for full original bytes. Gate passed all lint stages and is compiling tests.
Base-relative diff check is clean and its line counts match the requested release edits. Rust unit and integration tests are passing; full gate continues. Byte-comparison attempts were inconclusive because repository-object output is shortened by the environment; the reviewed diff is the scope evidence.
SIMD tests and aarch64 NEON tests under qemu passed, as did the validation-report comparison. Gate is now checking no_std mode; no release-file changes were needed after testing.
Gate stopped at Go staticcheck because its default cache is read-only. Rust std, SIMD, no_std, docs and microcontroller checks passed. Rerun with cache directories under target; no repository code change is needed.
Gate retry uses writable caches under target. Release and version checks passed again; C lint is running. The requested release edits remain unchanged.
Gate retry is still in the C smoke-test lint pass. No new failures or code changes; waiting for the declared gate to finish.
Writable-cache retry passed Go staticcheck and golangci-lint with zero issues. Go race tests are running; the release scope remains unchanged.
Go race tests and benchmark check passed. Gate now runs Go cross-builds before the remaining language binding checks.
Second gate attempt passed Go race tests and cross builds, then failed because the environment Git wrapper altered git archive binary output. Rerun with system Git selected through a target-local symlink on PATH, retaining writable caches; no source changes.
Exact byte comparison through system Git now passes for every requested release file. Only the mandated worker note is additional. Full gate retry is repeating C lint with system Git and writable caches.
Third gate run passed lint and Rust/SIMD suites again; aarch64 and later stages are continuing. No changes beyond the requested release files and this required note.
System Git fixed the standalone Go archive test, which now passes. Ada proof passed all 26 checks; optional gnatcheck is absent and skipped by the gate. Remaining binding tests continue.
Final: all requested release edits are written and exact scope comparison passed, excluding mandatory notes. Gate reached R after Ada and both 2803-check C smoke tests passed, then failed r/tests/testthat/test-physstats.R:52 because r/DESCRIPTION is 0.1.1 while the C library is 0.1.2. R metadata is outside the explicitly allowed file list; recorded NEEDS_OWNER.json and stopped without changing R.
