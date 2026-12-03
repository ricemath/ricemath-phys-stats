Implement the authorized ctypes package over the existing C ABI.
Read the ABI, export order, fixture-result format and gate before writing wrappers.
Add failing package tests first, then implement and run focused checks and the full gate.
ABI confirmed: 60 numerical exports and three utilities; array outputs, no result structs or enum outputs. Initial package tests fail as expected before implementation.
Generated 32 wrappers and all C prototypes; focused replay started. Ruff INP001 requires an unlisted test-package initializer, so scope clarification is required.
Focused replay passed: 487 tests in 2.10 s. All-rules lint now reports only INP001; the required extra initializer is outside the packet scope. Running the full gate to verify the remaining project checks.
Replayed 487 cases successfully; strengthened error checks to compare the exact per-call C reason. Only INP001 remains after formatting; full gate is checking the existing C and Rust paths.
Owner question recorded in NEEDS_OWNER.json: recommend authorizing python/tests/__init__.py, preserving the required lint command. Existing gate checks have reached the Rust/C replay tests without failure.
Stopped for owner scope decision: full gate passed every existing step, including 1049 WebAssembly bit replays, then exited 1 solely on Ruff INP001. Python tests: 487 passed in 1.65 s; format and diff checks clean. NEEDS_OWNER.json recommends authorizing the test-package initializer.
