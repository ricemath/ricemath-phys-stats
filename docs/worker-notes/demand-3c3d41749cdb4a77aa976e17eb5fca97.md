# PHYSSTAT-ASIMOV-SIGNIFICANCE

Implement `asimov_discovery_z`, `asimov_discovery_z_unc` and `asimov_exclusion_z` in `src/asimov.rs` from the module doc (series `g` for `|x| <= 0.5`, stable `h`, profile form with the first-order terms in `lead`). Prove them with `tests/asimov.rs` (fixture replay plus route P) and set `spec/asimov.yaml` to `implemented`. No other file changes. Gate must end `GATE GREEN`.

- Read the stub, spec, `Float`/`Error` helpers and the oracle operation order. Next: write `tests/asimov.rs`, then the functions.
- Tests failed to compile: the three functions were missing. Wrote `g`/`h` and the three functions with the stub's operation order, and set the spec to `implemented`. Next: `cargo test --test asimov`.
- 2026-12-01T09:21:20Z launcher: no commit for 60 s; 570 s elapsed. Files changed so far: docs/worker-notes/demand-3c3d41749cdb4a77aa976e17eb5fca97.md, tests/asimov.rs.
- 2026-12-01T09:23:20Z launcher: no commit for 60 s; 690 s elapsed. Files changed so far: docs/worker-notes/demand-3c3d41749cdb4a77aa976e17eb5fca97.md, spec/asimov.yaml, src/asimov.rs, tests/asimov.rs.
- 2026-12-01T09:24:20Z launcher: no commit for 60 s; 750 s elapsed. Files changed so far: docs/worker-notes/demand-3c3d41749cdb4a77aa976e17eb5fca97.md, spec/asimov.yaml, src/asimov.rs, tests/asimov.rs.
