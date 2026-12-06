Implement MATLAB two-output error handling and fixture replay, following the existing C detail contract.
Read repository rules and the part-one binding before writing failing error tests.
Use the authorized generator, generated wrappers, gateway and fixture producer changes only where required.
Run focused Octave tests and the project gate; record replay count and timing here.
Read the core Display and C detail contract; wrote error tests first and am checking their expected failure.
Generated two-output wrappers, added C detail conversion and core Display messages; replay now checks every native row and missing-environment failure.
Focused tests pass all 1049 rows. Added an optional native error-detail stream to verify reason, mask and every populated numeric field without changing existing replay consumers.
All focused tests pass including native error-detail replay; the first gate run stopped in the unrelated Go race build with disk quota exceeded. Investigating storage constraints before retrying.
C lint found gateway complexity above its limit; extracted failure cleanup and error conversion into a small helper without exceptions. Retrying the gate with checkout-local temporary/cache directories.
MATLAB style, lint, metric, GCC, clang-tidy and cppcheck checks now pass. The checkout-local scratch directory allowed the Go race test to pass; cross builds are still running.
Focused Octave suite: 1049 replay rows, zero differences, 6.585 seconds. The gate references an undefined have helper; final run exports the ordinary command-availability helper so MATLAB and other available checks actually run, without editing tools/gate.sh.
The prior gate reached the final XLL harness, where Wine could not create its server directory under read-only /run/user/1000. Preparing checkout-local XDG_RUNTIME_DIR for the next gate invocation; no source change is needed.
Final gate now uses checkout-local TMPDIR, GOCACHE, XDG_CACHE_HOME and XDG_RUNTIME_DIR to avoid sandbox write restrictions; all implementation and focused checks are complete.
Final gate passed Go, Rust, Python, wasm and Perl checks and reached MATLAB; MATLAB generation, miss_hit and gateway lint are passing.
