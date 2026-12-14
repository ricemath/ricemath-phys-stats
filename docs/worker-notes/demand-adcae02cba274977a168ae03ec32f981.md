I will inspect the merged Ada fixture reader, float helpers, and replay work against the packet.
I will keep changes within Ada and this required progress record.
I will add or repair focused tests before implementation changes, then run the project gate.
I will report any source or owner constraint that prevents completion.
The merge contains reader/replay tests but no float helpers. Root PROVENANCE.md has no libm source permission, and the row restricts edits to ada/; I will isolate that owner decision after useful reader validation.
The initial AUnit run failed because the malformed row is line 4, not line 3. New number-parser tests failed on a leading tab before the implementation repair; all seven AUnit cases now pass.
The full gate is running. The direct formatter needs the gate's GPR_PROJECT_PATH=/usr/share/gpr setting; I am checking formatting with that setting and preparing the provenance scope question.
Eight AUnit cases now pass, including empty-field positions and replay boundary checks. The merged test helpers needed formatting; that is repaired. NEEDS_OWNER.json records the root provenance and no-upstream-port conflict for the remaining libm work.
- 2026-12-14T23:37:50Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, ada/tests/fixture.adb, ada/tests/replay.adb, ada/tests/replay.ads, ada/tests/run_tests.adb, docs/perl.md, docs/worker-notes/demand-adcae02cba274977a168ae03ec32f981.md, perl/t/00-dist.t.
Ada format checks pass. The gate passed lint checks and is running the existing Rust test suites; no gate failure has been reported.
The gate passed Rust and C tests, including cross-binding checks, and reached documentation checks. No additional source changes are needed for the reader repairs.
The gate stopped at Go staticcheck because its default cache is read-only. I am rerunning with XDG_CACHE_HOME under target/ada/cache; this changes only the process environment and generated build files.
- 2026-12-14T23:40:53Z launcher: no commit for 60 s; 427 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, ada/tests/fixture.adb, ada/tests/replay.adb, ada/tests/replay.ads, ada/tests/run_tests.adb, docs/perl.md, docs/worker-notes/demand-adcae02cba274977a168ae03ec32f981.md, perl/t/00-dist.t.
The gate rerun uses a writable process cache. Reader fixes, eight passing AUnit cases, and the source-policy question remain ready for review.
The rerun passed early checks and is continuing through C analysis. The only unfinished implementation is the Ada float helpers and libm ports, pending the recorded owner source-policy decision.
The writable cache fixed staticcheck; Go staticcheck and golangci-lint report zero issues. The gate is running the Go tests and later language checks.
The gate rerun passed Go lint, race tests, benchmarks and cross-builds, then failed at its standalone-module archive step because git archive did not yield a tar archive. I am checking the launcher restriction and running the Ada proof step directly.
GNATprove directly proved all 26 checks. The launcher git command returns an archive with a bad checksum (confirmed with Python tarfile); the gate cannot reach GATE GREEN here without correcting that external command behavior.
Stopped with reader parsing repairs, corrected line diagnostics, formatted helpers, eight passing AUnit cases and 26 proved checks. Float helpers/libm ports remain pending NEEDS_OWNER.json; the full gate is blocked by the invalid git archive checksum.
