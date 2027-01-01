Fix the Python number-form post-check findings without changing dispatch behavior.
Read repository rules and generator inputs, then update types at their source.
Run focused Python, generator, and lint checks; the factory runs the full gate.
Reproduced the type errors; regenerated missing ratio-interval stubs and narrowed conversion/callable annotations. Focused checks are running.
Focused tests: 67 passed, 3 installed-wheel checks skipped; pyright now reports zero errors and vulture is clean for the affected module/test. Running generator, lint, coverage, and installed-wheel verification next.
Language coverage and assistant checks pass; 100 percent public typing, cargo fmt/clippy, and repository lint checks pass. Refurb found one test-helper simplification, now corrected; the fresh wheel has been built for installation tests.
All Python source-package tests pass: 1269 passed, 3 wheel-only skips in 8.80 s. Initial wheel replay command used the wrong working-directory paths; corrected the command to absolute paths and reran.
Fresh installed wheel: 10 passed, including compiled-backend location and equal-bit replay. Extended ratio-interval regression coverage to optional priors, and corrected generated hardness keyword names to the existing runtime signature.
Final source-package run: 1271 passed, 3 wheel-only skips. Ruff caught the added selector branch exceeding complexity 10; replaced repeated positional-kind lookup with one zipped argument/kind sequence, without a lint exception.
Combined list and variadic-prior collection keeps the selector within the existing complexity limit. Ruff now passes without exceptions; final source and installed-wheel regression runs are in progress.
Completed: 1271 source-package tests passed (3 wheel-only skips); fresh wheel checks 10 passed and installed number-form/replay checks 61 passed. Pyright, verifytypes (100%), Ruff, Refurb, Vulture, generator, language coverage, assistant, cargo fmt/clippy and repository lint checks passed. Full gate intentionally left to the factory as instructed.
