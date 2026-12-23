Continue the existing documentation implementation under packet revision 6.
Check the repository rules and preserve the existing page and language corrections.
Correct the Excel inclusive Poisson tail help comment and regenerate its JSON.
Run focused documentation validation and the declared project gate; record evidence.
Confirmed both stale Excel descriptions with a failing assertion; corrected the comment, regenerated JSON, and passed the metadata assertion and page checks.
Full gate is running. The broader audit found batch_kernel lacks explicit Inputs, It fails when and Method labels; its facts already appear in Result. Checking inherited Wikipedia links with HTTP HEAD requests.
All 28 distinct Wikipedia URLs returned HTTP 200. Added first-use links or hover definitions and the missing batch_kernel labels; page checks still pass.
Overview, all 32 function sections, call map, and three SVG safety/reference checks pass. The comment-only comparison found an inherited blank separator in poisson.rs; checking that diff before final validation.
The source comparison failure came from truncated git-show output, not the file. Reading original blobs confirms every non-doc Rust line is unchanged; cargo doc with warnings as errors passed in the gate.
Used zero-context per-file diffs to avoid source-read truncation: every changed Rust line is a doc comment in all 11 modules. This is the verified source-only result.
Gate stopped at Go staticcheck because its default cache is outside the writable checkout. Rerun the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/.
