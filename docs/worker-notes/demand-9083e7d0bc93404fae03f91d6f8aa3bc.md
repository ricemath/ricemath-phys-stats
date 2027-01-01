Continue the existing uncertainty implementation and resolve the retained number-form inventory failure.
Read the repository rules and inspect the generated forms, root exports, and inventory checks.
Make the smallest authorized correction, then run focused Rust tests and relevant generation/lint checks.
The full gate is reserved for the factory under this session's explicit execution restriction.
Reproduced the retained failing test: the scanner keeps generic bounds in names, and the generated uncertainty forms also lack root re-exports. Correct both and rerun the API/inventory readers.
Added the 11 missing root exports and a generic-aware name parser with a regression test. Generator checks and bibliography pass. mw-test selected unrelated Python files, so rerun with --full to keep the explicit Rust test set.
