Repair the reported Python example test type-check failure within the authorized task paths.
Read the repository plan and rules, then inspect the example test and package declarations.
Keep the API coverage assertion meaningful and run focused checks plus the project gate.
The package creates __all__ dynamically and its stub omits it; the documentation test now reads that required runtime entry through vars(stats), preserving the coverage check. Ruff and focused pyright pass; running all Python tests and the gate next.
All 971 Python tests passed in 4.49 seconds, including the thread and example checks. The full gate is still running its C lint stage; no additional code changes are needed.
The gate has passed Rust, no_std, C, WebAssembly, documentation, Ruff and all 971 Python tests; it is completing the Perl checks. The reported pyright error is resolved without modifying package stubs or protected files.
Finished: focused pyright reports zero errors, Ruff check and format pass, all 971 Python tests pass, and tools/gate.sh exits 0 with final line GATE GREEN. Work is ready for the launcher to retain.
