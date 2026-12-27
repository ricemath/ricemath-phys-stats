I will inspect the plan and current notice/package handling before editing.
I will implement the crate notice generator and package propagation within the authorized paths.
I will add focused checks for wheel/npm/C notice contents and fix the known Python formatting issue.
I will run only relevant focused tests and gate steps because the full gate exceeds this run's time budget.
The notice generator now uses Cargo metadata plus normal, non-proc-macro tree edges for each lockfile.
It writes exact third-party licence files and preserves the pre-existing NOTICE section; libm is MIT.
Go copy tests pass. The npm test first exposed a stale ignored NOTICE, then passed after synchronizing the build output.
Final focused notice, Python lint, formatting, syntax, and tracked-copy comparisons pass; no local wheel exists to replay.
