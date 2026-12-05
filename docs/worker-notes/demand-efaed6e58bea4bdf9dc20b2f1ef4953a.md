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
