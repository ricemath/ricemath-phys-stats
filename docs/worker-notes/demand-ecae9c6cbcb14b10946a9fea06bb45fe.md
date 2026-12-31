Continue the gate prerequisite implementation and resolve the retained regression failure.
Read the repository plan and gate tests before changing the smallest necessary file set.
Verify missing-tool failures and the packaged Rust regression test with focused checks.
The full gate is reserved for the factory by the session instructions.
Reproduced 36 Node failures: the isolated gate lacks its sourced helper and newer tool stubs; the packaged Rust test also needs its repository-only guard.
