I will inspect the repository plan and existing number/error exports before editing.
I will adapt the requested exact-number support to the current crate APIs and task scope.
I will add only necessary source/docs/changelog changes and run focused Rust checks plus the gate.
I will record findings and next steps here during the run.
Focused tests passed (4 number tests); compilation surfaced only dead-code warnings for helper functions.
I added the requested helper keepalive and explicit pair/Fraction equality assertions; next I will run lint and gate checks.
The lint baseline was added through its joined part; lint standard, self-test, Ruff, focused tests, and clippy pass.
The full gate is still running through its crate packaging step; I will capture its final status and inspect the diff.
