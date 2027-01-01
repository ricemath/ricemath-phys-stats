Continue the existing uncertainty implementation and resolve the retained number-form inventory failure.
Read the repository rules and inspect the generated forms, root exports, and inventory checks.
Make the smallest authorized correction, then run focused Rust tests and relevant generation/lint checks.
The full gate is reserved for the factory under this session's explicit execution restriction.
Reproduced the retained failing test: the scanner keeps generic bounds in names, and the generated uncertainty forms also lack root re-exports. Correct both and rerun the API/inventory readers.
Added the 11 missing root exports and a generic-aware name parser with a regression test. Generator checks and bibliography pass. mw-test selected unrelated Python files, so rerun with --full to keep the explicit Rust test set.
Focused Rust checks pass: number_forms (6), api_names (3), doc_examples (16), uncertain_rest (16). Formatting, Clippy all root targets, generator completeness, bibliography, Ruff, and lint-standard/self-test pass; next check README and sverif plus no_std compatibility.
The same four focused Rust test files pass without default features, confirming no_std compatibility. Added a changelog entry for the root exports and scanner fix; README/sverif and binding readers are running.
Binding coverage and validation-report coverage pass (four tests). The focused default/no-default Rust tests and root-target Clippy are green. Waiting for the packet-requested sverif run; no additional implementation changes are needed.
Finished: README, plain-API preservation, and sverif pass (sverif: 47 tests, 39.85 s); specs and generation checks remain green. The retained export/inventory failure is resolved with regression coverage. Full tools/gate.sh is intentionally left to the factory, as required by the session restriction.
