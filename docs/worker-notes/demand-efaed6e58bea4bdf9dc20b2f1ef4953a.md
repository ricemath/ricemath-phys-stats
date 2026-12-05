Implement the four-function Windows XLL, its own ABI declarations, and registration harness.
Read repository rules and existing C interfaces before writing the harness first.
Add only the authorized XLL gate steps and AGENTS quality item; preserve existing steps.
Run focused cross-build/harness checks and the project gate, recording tool availability and timings.
Harness written first; initial compilation fails on missing xll_abi.h as expected. All XLL tools and Rust target are installed. Network is prohibited, so public Excel reference text cannot be read in this session; no SDK source was read.
Implemented ABI assertions, scalar UDF X-macros, registration, TLS results and error mapping. Harness includes failed-registration cleanup and exact-bit checks; adding all gate steps next.
All four gate steps are now present; focused Windows build is running. Two attempts to source a shell excerpt failed in the wrapper before any checks; using a Python-selected exact gate excerpt resolves that wrapper issue.
Strict cross-build found and fixed aggregate initialization, harness variable shadowing, and msvcrt format portability. Re-running cross-build and static analysis before the Wine tests.
Cross-build now passes. Clang-tidy required direct includes and explicit pointer-copy casts; bit comparison now copies double representations into uint64_t values. Full gate is running alongside the focused XLL checks.
Clang include-cleaner needs the specific MinGW API headers rather than windows.h in the C files; added those direct includes without reading SDK text. Existing gate progressed through Rust checks and is running Go tests; existing optional Go checks report an undefined have helper.
Added lifecycle checks for xlAutoClose and manager information. Rust, Go, C smoke, wasm replay, Python and Perl checks have passed in the full gate; XLL static analysis is running again after its final direct-header fix.
Clang-tidy passes. Cppcheck found three const-correctness improvements; applied them. First full gate reached the XLL checks and stopped on these findings; rerunning the full gate with the fixes.
Exercised missing-compiler and missing-target paths with shell mocks: each produces four SKIPPED lines and GATE GREEN. Missing wine skips its harness step and retains GATE GREEN. Fresh-prefix Wine harness is starting; second full gate is in progress.
Wine could not start because inherited XDG_RUNTIME_DIR points to read-only /run/user/1000. Re-running tests with XDG_RUNTIME_DIR set to the writable target/xll directory; no source or gate workaround is needed for this sandbox limitation.
Second full gate passes every build/lint through XLL (static 0 s, cross-build 3 s, C lint 9 s), then Wine fails before loading the harness. Overriding XDG_RUNTIME_DIR and TMPDIR does not change Wine's socket location; investigating tool-supported relocation without touching host services or files.
