# Release 0.1.0: owner checklist

Release 0.1.0 is prepared locally and has not been published. The owner performs the first publish.
This preparation keeps `publish = false`; no publish command or tag is executed by this row.

1. Review the README, changelog, provenance, validation report and the open points below.
2. Decide whether to keep `tests/fixtures/`, `tools/` and the worker notes in the package.
   The current file list includes them. The task estimated fixtures at about 0.15 MB;
   the files currently total 97,620 bytes (about 0.10 MB), including `MANIFEST`.
3. Remove `publish = false` from `Cargo.toml` when authorizing the first publish.
4. Run `tools/gate.sh` and require its last line to be `GATE GREEN`.
5. Run `cargo package --offline --locked --list` on the clean release checkout; review the files.
6. Run `cargo publish --dry-run` and review the package verification result.
7. Run `cargo publish` to publish version 0.1.0.
8. Tag the published release `v0.1.0`.

## Package contents measured during preparation

The list below is the output of `cargo package --offline --locked --list --allow-dirty`.
Cargo includes `tests/fixtures/` and `tools/`, including the oracle generators and lint tools.
Cargo also lists generated `.cargo_vcs_info.json` and `Cargo.toml.orig`.

```text
.cargo/config.toml
.cargo_vcs_info.json
.gitignore
AGENTS.md
CHANGELOG.md
CITATION.cff
CLAUDE.md
Cargo.lock
Cargo.toml
Cargo.toml.orig
LICENSE-APACHE
LICENSE-MIT
NOTICE
PLAN.md
PROVENANCE.md
README.md
deny.toml
docs/guide/asimov-discovery-and-exclusion-significance.md
docs/guide/gaussian-p-values-and-significances.md
docs/guide/observed-count-significance.md
docs/guide/poisson-probabilities-and-confidence-limits.md
docs/metadata.toml
docs/release-checklist-0.1.md
docs/validation-report.json
docs/worker-notes/demand-4c0c2ad4e206422680e2a030d30cda14.md
examples/validation_report.rs
rust-toolchain.toml
spec/asimov.yaml
spec/asymptotic.yaml
spec/cls.yaml
spec/counting.yaml
spec/fc_poisson.yaml
spec/lee.yaml
spec/limits.yaml
spec/normal.yaml
spec/onoff.yaml
spec/poisson.yaml
src/asimov.rs
src/asymptotic.rs
src/cls.rs
src/counting.rs
src/error.rs
src/fc_poisson.rs
src/float.rs
src/lee.rs
src/lib.rs
src/limits.rs
src/normal.rs
src/onoff.rs
src/poisson.rs
src/solve.rs
tests/asimov.rs
tests/asymptotic.rs
tests/cls.rs
tests/common/mod.rs
tests/counting.rs
tests/doc_examples.rs
tests/fc_poisson.rs
tests/fixtures/MANIFEST
tests/fixtures/cases.tsv
tests/fixtures/cases_f32.tsv
tests/fixtures.rs
tests/lee.rs
tests/limits.rs
tests/normal.rs
tests/onoff.rs
tests/poisson.rs
tests/replay_guard.rs
tools/check_fixtures.py
tools/check_specs.py
tools/gate.sh
tools/lint/baseline.txt
tools/lint/check_lints.py
tools/lint/clang-tidy.yaml
tools/lint/clippy.toml
tools/lint/ruff-baseline.toml
tools/lint/ruff.toml
tools/lint/tsconfig.lint.json
tools/oracle/README.md
tools/oracle/formulas.py
tools/oracle/gen_fixtures.py
```

## Open points carried from PLAN.md

- Bounds use a numpy float model with rounded `math.erfc` and `math.lgamma` in place of libm;
  a different operation order or libm error above an ulp may need the factor 4 of `k`.
- Li-Ma near balance and `onoff_q` near `s_hat` have large tolerance factors by design,
  from rounding `alpha n_off` and the profiled background. The validation report exposes these errors.
- No comparison with pyhf, ROOT, published Feldman-Cousins tables or another package was made.
- Speed remains unmeasured; each Feldman-Cousins grid point needs one acceptance interval.
- MSRV 1.85 is declared and guarded by clippy's `incompatible_msrv` lint; no 1.85 toolchain
  build has been performed.
- No CI workflow file exists; adding one remains an owner step.

## crates.io package

Output line of the gate step `crates.io package: file list and size`:

```text
crates.io package: 65 files, archive 131119 bytes
```

Extra paths in the `include` list of `Cargo.toml` (also in the tuple `EXTRA` of the gate step):

- `/docs/guide/**`: `tests/doc_examples.rs` reads nine guide pages with `include_str!` and
  `docs/guide/index.md` at run time.
- `/docs/metadata.toml`: `tests/doc_examples.rs` reads it with `include_str!`.
- `/tools/gate.sh`: `tests/lint_standard.rs` reads it with `include_str!`.

Without these files the test targets of the package do not compile.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-phys-stats`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-phys-stats-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: add the environment `crates-io` with required
   reviewers.
3. Remove `publish = false` from `Cargo.toml` before the first publish; push a tag `v<version>`
   for each later version.

Proof run once (not a gate step), last line of each command:

- `cargo package --allow-dirty --offline`:
  `Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.34s`
- `cargo test --offline` in a copy of `package/ricemath-phys-stats-0.1.0/` outside the
  repository: `error: test failed, to rerun pass `--test doc_examples``. It does not pass.
  The test targets compile; these tests fail because they read files of the repository that the
  package does not hold, and the owner fix forbids a change to the tests:
  - `tests/doc_examples.rs` `package_and_repository_metadata_fit_search_limits`: cargo rewrites
    `Cargo.toml` in the package, so `keywords` is no longer on one line.
  - `tests/doc_examples.rs` `readme_and_guide_links_resolve_and_index_covers_tasks`: README links
    to `docs/go.md` and other documents.
  - `tests/fn_docs.rs` (6 tests): runs `tools/lint/check_fn_docs.py`.
  - `tests/sverif.rs` `d1_9`, `d5`, `d6_2`, `d6_4`, `d6_5`: read `PLAN.md`, `spec/`, `docs/` and
    build the C, WebAssembly, Python and Go bindings.
  Open point for the owner: mark these tests as repository-only (for example skip them when
  `PLAN.md` is absent), or add these folders to the package.
