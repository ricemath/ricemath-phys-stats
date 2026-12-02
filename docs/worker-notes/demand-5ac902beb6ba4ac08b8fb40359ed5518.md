Read repository rules and the six function modules and specs before editing.
Add concise Usage, Errors, Examples, and See also sections for the 17 requested functions.
Preserve all signatures and implementation behavior; use crate-root doctest imports.
Validate doctests, intra-doc links, and the declared project gate.
Read the six modules, specs, shared checks, root exports, and gate; existing examples provide source-backed inputs and expected values. Now updating only public rustdoc blocks.
- 2026-12-02T09:31:14Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-5ac902beb6ba4ac08b8fb40359ed5518.md.
Added all 17 Usage and See also sections and crate-root doctest imports; clarified finite-input and solver errors. Checking doctests and rustdoc links next.
All 32 doctests and formatting passed. Structural checks verified ordered sections for 17 functions, preserved summaries, Usage at most eight lines, and no non-rustdoc source edits. Running the full gate.
The gate passed fixture/spec checks, formatting, clippy, lint checks, all standard-mode tests and doctests, and validation-report comparison. The no_std test build is in progress; rustdoc and target-build checks follow.
Complete: tools/gate.sh ended GATE GREEN, including standard/no_std tests, all 32 doctests in each mode, rustdoc with warnings denied, and the microcontroller build. Source changes are confined to rustdoc for the 17 requested functions; signatures, implementations, tests, and fixtures are unchanged.
