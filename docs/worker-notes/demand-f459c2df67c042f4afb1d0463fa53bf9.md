Implement the C99 smoke program and its gate step within the named task paths.
Read the plan, public header, Rust C API tests, and existing C lint before writing checks.
Prove exported calls, ABI layouts, exact values, and structured error details for both types.
Run a reversible field-order mutation and the project gate; record the count and outcome here for the launcher commit.

Read header and C API unit-test contracts: 67 exports, one detail struct, array results. Generate C checks directly from fixture rows; mutate detail field order because no result struct exists.
- 2026-12-03T10:41:26Z launcher: no commit for 60 s; 123 s elapsed. Files changed so far: docs/worker-notes/demand-f459c2df67c042f4afb1d0463fa53bf9.md.

Wrote the macro-driven smoke test directly from fixture rows (60 numerical exports plus 3 fixed exports); focused compilation and value checks are next.

Focused smoke passed: 1729 checks. Mutation: swapped expected/found in the only ABI struct (detail), regenerated header; smoke exited 1 and named both offset checks. Restored source/header byte for byte.

GCC strict analyzer passed. Clang-tidy requested macro parentheses and byte-oriented output comparisons; cppcheck found an unused expected.code assignment. Addressed these without suppressions; rerunning linters, then full gate.

Verified the exact smoke gate block with cc unavailable: prints SKIPPED: cc is not installed, exits 0, and ends GATE GREEN. Full gate is running.

Clang-tidy and cppcheck now pass without suppressions. Smoke source is 354 lines; gate addition is 5 lines. Full gate has passed Rust clippy and fixture/spec checks and is running C lint with sanitizers.

Final focused compile/run passed 1729 checks in 0.014 seconds. The missing-cc smoke branch passed; waiting for the complete gate before handoff.

Full gate passed C analyzer, ASan/UBSan, clang-tidy, cppcheck, Python and shell lint; workspace Rust tests are passing. No C API correction was needed.
COMPLETE: nice -n 10 tools/gate.sh exited 0 and ended with 1729 checks and GATE GREEN. Workspace/no_std tests, docs, embedded build, and C lint/sanitizers passed. Commit message evidence: 1729 checks; swapping expected/found in the sole ABI struct (detail; no result structs exist) failed both offset checks, then source/header were restored byte for byte.
- 2026-12-03T10:46:19Z launcher: no commit for 63 s; 416 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-f459c2df67c042f4afb1d0463fa53bf9.md, tools/gate.sh.
