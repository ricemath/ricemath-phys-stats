Implement the scalar batch API within the authorized scope.
Read the plan and provenance, then choose fixed-arithmetic candidates.
Write failing lane-equivalence and length tests before implementing kernels.
Update required specifications and user pages, then run the project gate.
Tests first: batch imports failed as expected. Added one scalar batch function with shape errors and bounded stack chunks; now checking lane equivalence.
Focused tests pass in both float types. Added batch spec and report replay using existing oracle rows; checking lint and documentation coverage next.
All lane tests and clippy pass. Documented the Rust batch API and marked its absence on binding pages; report generator now replays batch outputs through existing oracle checks.
Candidate rationale for the launcher commit message: choose onoff_profile_b, whose stable quadratic uses fixed arithmetic and sqrt. One function is sufficient under the owner answer.
Exclude normal_sf and normal_cdf (erfc); z_from_p (iterative inverse and logs); poisson_pmf (exp, log and series), poisson_cdf and poisson_sf (tail sums with early stop).
Exclude upper_limit, lower_limit, central_interval (root search); asimov_discovery_z, asimov_discovery_z_unc, asimov_exclusion_z (logs or convergent series); discovery_p_value (Poisson tail and inverse normal), lr_discovery_z (log or convergent series), discovery_count (search).
Exclude cls_values (Poisson tails), cls_upper_limit and cls_expected_limits (root/quantile searches); fc_acceptance and fc_interval (ranking and grid searches).
Exclude p_value_from_q, p_value_q_tilde and cls_from_q (normal tails); expected_cls_limit (inverse normal); li_ma_z and onoff_q (logs or convergent series); gross_vitells_p_global and trials_factor (exp and normal tail); sidak_p_global (log1p and expm1).
First gate stopped at a Python line-length violation in the spec checker; fixed the line without lint exceptions. Added mixed fixture lanes and direct f32/f64 bit comparisons before the next gate run.
Direct bit checks and mixed fixture batches pass. Fixed the remaining spec-checker line length; all Python changes now pass ruff.
The gate now passes specs, user pages, rustdoc, formatting, clippy and lint standard v1. It is proceeding through C checks and the full repository test matrix.
Final review: no allocation or unsafe code was added; all length checks precede writes, lane errors remain independent, and existing fixtures are unchanged. Full gate remains in progress.
C static analysis is still running in the gate. No implementation changes are needed from the checks completed so far.
The gate continues through the full test matrix; all new batch tests and completed checks pass.
The gate continues through the full test matrix; all new batch tests and completed checks pass.
The gate continues through the full test matrix; all new batch tests and completed checks pass.
Rust workspace tests, no_std tests, cross-binding checks, report comparison and rustdoc all passed. Gate stopped at Go staticcheck because its default cache directory is read-only; rerunning with writable cache environment variables.
Full gate rerun continues with writable external-tool caches; no further code changes.
Full gate rerun continues with writable external-tool caches; no further code changes.
Full gate rerun continues with writable external-tool caches; no further code changes.
Writable cache rerun passed Go linters but exposed a binding coverage test that expects every Rust function in Go. Updating that function inventory to recognize the explicitly Rust-only batch API, as authorized by the owner hint.
Updated the Go export inventory test to exempt exactly the two documented Rust-only exports while retaining the 30 scalar port checks. Focused Go coverage and documentation tests pass; starting the final full gate.
Final full gate is running after the Go inventory fix; checking every configured language and target with writable caches.
Final full gate is running after the Go inventory fix; checking every configured language and target with writable caches.
Final full gate is running after the Go inventory fix; checking every configured language and target with writable caches.
Gate passed Rust, no_std, Go race tests, benchmarks and cross builds. It stopped when git archive produced no tar data for the standalone Go-module check; investigating the local git command environment.
The system Git binary produces the read-only archive correctly. Using it for the gate through a temporary PATH entry; no repository Git write is performed.
Gate rerun continues with writable caches and the system Git read-only archive command; source code remains unchanged.
Gate rerun continues with writable caches and the system Git read-only archive command; source code remains unchanged.
Gate rerun continues with writable caches and the system Git read-only archive command; source code remains unchanged.
Gate rerun continues with writable caches and the system Git read-only archive command; source code remains unchanged.
Gate rerun continues with writable caches and the system Git read-only archive command; source code remains unchanged.
C, WebAssembly and Python checks passed, including built-wheel tests. Gate stopped when the Perl source list contained a tool-output truncation marker; inspecting the file-list command rather than changing Perl code.
The Perl list failure comes from the find shim truncating NUL-separated paths. Using system find for that read-only list. Clarified the crate overview for BatchError and added the kernel utility Errors section before the final gate run.
Read-only system text utilities are selected in the temporary gate PATH to preserve pipeline output. The gate command, lint settings, and test scope are unchanged.
Full gate continues with intact read-only command output; all completed checks pass.
Full gate continues with intact read-only command output; all completed checks pass.
Full gate continues with intact read-only command output; all completed checks pass.
Full gate continues with intact read-only command output; all completed checks pass.
Full gate continues with intact read-only command output; all completed checks pass.
Full gate continues with intact read-only command output; all completed checks pass.
Full gate continues with intact read-only command output; all completed checks pass.
Full gate continues with intact read-only command output; all completed checks pass.
Every check through XLL static analysis passed. The last Wine harness failed because its default runtime directory is read-only; redirecting XDG_RUNTIME_DIR to a writable temporary directory.
Wine still selects /run/user/1000/wine despite XDG_RUNTIME_DIR, TMPDIR and WINE_SERVER_DIR overrides. That runtime directory is read-only in this sandbox. No protected runtime path or gate check was changed.
All implementation, documentation and tests are written. Every gate check before the final Wine harness passed, including Rust workspace/no_std tests, batch bit/error tests, report comparison, Go race/cross-build checks, Ada, C, WebAssembly, Python wheels, Perl, MATLAB, Excel and XLL static analysis.
Factory testing must run excel-xll/tests/harness.c under Wine with writable runtime storage. The local gate exits at that environment restriction and does not print GATE GREEN.
Completed code handoff: scalar onoff_profile_b_batch, BatchError, batch_kernel, tests, specs, validation report, user pages and the Go inventory exception are ready. Candidate-by-candidate commit rationale is recorded above for the launcher. No Git write, push, tag or publish was performed.
