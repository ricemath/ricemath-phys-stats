Repair the reported Python example test type-check failure within the authorized task paths.
Read the repository plan and rules, then inspect the example test and package declarations.
Keep the API coverage assertion meaningful and run focused checks plus the project gate.
The package creates __all__ dynamically and its stub omits it; the documentation test now reads that required runtime entry through vars(stats), preserving the coverage check. Ruff and focused pyright pass; running all Python tests and the gate next.
All 971 Python tests passed in 4.49 seconds, including the thread and example checks. The full gate is still running its C lint stage; no additional code changes are needed.
