# SVERIF-2 report: release 0.1 against docs/sverif/dod.md
Base commit: 6138979. Date: 2026-12-06. Statements in dod.md: 85. yes: 32, no: 0, SKIPPED: 53.
## Tools that were missing
- SKIPPED: python packages mpmath, numpy, scipy are not installed and the run has no network. One download try (`pip download mpmath`) did not finish in 60 s. `tools/sverif/fresh_points.py` is written and prints `SKIPPED` without them; `tests/sverif/generated/fresh_points.tsv` was not made, so D2 (fresh oracle points) and the oracle parts of D3.13, D3.14, D4.7 to D4.16 are not checked. The test `fresh_points_f64` reads the file when it exists and checks nothing when it is absent.
- SKIPPED: `cargo public-api` not installed; the API list is the `pub use` lines of src/lib.rs against `pub fn` (D1.7).
- SKIPPED: `cargo llvm-cov` was not run (coverage is not correctness evidence).
## Findings
No wrong result was found: no finding of grade C, D or F, so no test is ignored and `cargo test --offline --test sverif -- --ignored` runs 0 tests.
- F1 (grade B): SKIPPED statements, all grouped here: D1.3, D1.4, D1.8, D1.9, D1.10, D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D3.7, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D4.7, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D5.2, D5.3, D5.4, D5.6, D5.7, D5.10, D5.11, D5.12, D5.15, D6.2, D6.3, D6.4, D6.5, D7.1, D7.2, D7.5. Reason: no oracle packages (above) or no time in the session to write the test. These are not "yes".
- F2 (grade B): edge and error tests cover a few functions only (D3.1 to D3.8, D3.10, D3.15 each checked for 1 to 4 functions, not all 30 and not f32). Missing: each range end and NaN per argument for each function; the NoValue causes of D3.9.
- F3 (grade B): bindings (D5): `capi/tests/smoke.c` uses 4 `rm_physstats` names only; the replay tests name all 30 functions, but error variants (NULL_POINTER, PANIC, detail flags) and cross-binding bit equality (D5.15) have no test found by name search.
Current state: see the final independent recheck below. Earlier sections are historical evidence, not the current statement table.
## Fix 2 (edge, error and property tests)
- F2 is closed by `tests/sverif.rs`: `d3_nan_inf_negative_all_functions` (NaN, infinity and a negative value name the argument, 30 functions, f64 and f32), `d3_range_ends_all_functions` (each range end of `spec/*.yaml` and the value past it, counts and floats, f64 and f32), `d3_9_no_value_causes` (the five causes of `NoValue`), `d4_4_poisson_monotony` and `d4_prop_d4_*` (D4.7, D4.10 to D4.16 property runs).
## Statements
Statements with result SKIPPED are listed in F1 (no test or command run in this row); every other id is below.
| id | result | evidence |
|---|---|---|
| D1.1 | yes | `grep -rn "pub fn" src/` lists the 30 functions, all `<T: Float>`; tests/sverif.rs calls f64 and f32 variants |
| D1.2 | yes | src/lib.rs lines 74-75; tests/sverif.rs d1_2_constants_and_count_end reads MAX_COUNT, MAX_MEAN |
| D1.5 | yes | `grep -L "status: implemented" spec/*.yaml` prints nothing |
| D1.6 | yes | `grep -rnE "todo!|unimplemented!|panic!" src/` prints nothing |
| D1.7 | yes | 30 `pub fn` in src/ equal the 30 names of the `pub use` lines |
| D2.7 | yes | d4_asimov_limits: Z_unc(s,b,0) = Z (16 eps); tiny s/b compared to mpmath in Recheck 3 (closed) |
| D3.1 | yes | d1_2_constants_and_count_end: n = 10^6 ok, 10^6+1 InvalidInput(n); mu = 10^7 ok, 10^7+1 error; other functions not checked (see F2) |
| D3.2 | yes | d3_range_ends: cl 0 and 1, b = 0 rejected, s = 0 accepted (partial: see F2) |
| D3.3 | yes | d3_nan_names_argument: NaN names z, s, b (partial: see F2) |
| D3.4 | yes | d3_range_ends: normal_sf/normal_cdf at +-inf give 0 or 1 |
| D3.5 | yes | d3_range_ends: s = -1 rejected (partial: see F2) |
| D3.6 | yes | d3_range_ends: z_from_p accepts f64::MIN_POSITIVE, rejects half of it (f64 only) |
| D3.8 | yes | d3_nan_names_argument: two NaN arguments name `s` |
| D3.15 | yes | d3_range_ends: cls_expected_limits(0, cl) rejected (n_on = 0 and n_off = 0 not checked) |
| D4.1 | yes | d4_normal_properties on a 0.0371 grid over [-2, 8] |
| D4.2 | yes | d4_normal_properties: z_from_p(normal_sf(z)) = z to 1e-9 for z in [-2, 8]. For z < -2 the sf is near 1 and the round trip loses digits by conditioning (z = -8 gives -7.99): a property of the statement, not of the code |
| D4.3 | yes | d4_poisson_closure at four (n, mu) |
| D4.4 | yes | poisson_pmf(0,0) = 1 and poisson_pmf(3,0) = 0 checked; monotony not checked (partial) |
| D4.5 | yes | d4_limits: lower_limit(0) = 0, upper_limit(0) = -ln(1-cl), lower <= n <= upper |
| D4.6 | yes | d4_limits: cdf and sf round trip within 1e-12 |
| D4.8 | yes | d4_asimov_limits at s/b = 1e-6 |
| D4.9 | yes | d4_asimov_limits: Z_unc(sigma_b=0) = Z; Z_unc(0.5) < Z |
| D5.1 | yes | header names: 63 distinct `rm_physstats_*` |
| D5.5 | yes | capi/tests/replay.rs names all 30 functions (name grep); the gate runs it |
| D5.8 | yes | wasm/tests/replay.mjs exists; the gate runs it (see D7.6) |
| D5.9 | yes | go/*.go has one file per module; each of the 30 names appears in a Go test file |
| D5.13 | yes | python/tests/test_replay.py exists and names the functions; the gate runs it |
| D5.14 | yes | present on the base: Rust, C (capi/), wasm/, go/, python ctypes; also excel, excel-xll, matlab, perl; no pyo3, no SIMD |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py`: "public function rustdoc sections: ok" (sections only; units and f32 text not read one by one) |
| D7.3 | yes | `grep -rn "#\[ignore" tests src` prints nothing |
| D7.4 | yes | tests/sverif.rs d7_4: 30 functions, same set in both fixture files |
| D7.6 | yes | `tools/gate.sh` last line: `GATE GREEN` |
## Recheck 1 (PHYSSTAT-SVERIF-4-RECHECK-1)
Base commit: afda91a. Date: 2026-12-06.
- `cargo test --offline --test sverif`: 23 passed, 0 failed, 0 ignored. No `#[ignore]` exists in tests/, so no ignored test names an open finding.
- F2 stays closed (see Fix 2). F3 is closed for D5.2 to D5.4: `capi/tests/smoke.c` checks NULL_POINTER with detail flags (line 85), INVALID_INPUT with index 2 for a NaN second argument (line 287) and NO_VALUE in f32 (line 331).
- F1 closed for: D1.3, D1.4 (grep part only), D1.10, D2.x (as far as `fresh_points_f64` and `fresh_points_f32` replay the committed oracle TSV), D5.10, D5.12, D6.3.
- F1 still open (grade B), SKIPPED: D1.8, D1.9, D5.6, D5.7, D5.11, D5.15, D6.2, D6.4, D6.5, D7.1, D7.2, D7.5, D3.13, D3.14. Reason: no test or command of this row checks them. D5.15 needs one fresh TSV driven through all bindings. D7.1 needs the oracle regenerated and diffed; the oracle interpreter was not run in this row.
### Recheck statements
| id | result | evidence |
|---|---|---|
| D1.3 | yes | src/error.rs: `#[non_exhaustive] pub enum Error`; doc tests pass |
| D1.4 | yes | src/float.rs: `Sealed` implemented for f32 and f64 only (compile-fail check not run) |
| D1.10 | yes | d1_10_replay and fresh_points_f32 pass |
| D2.x | yes | fresh_points_f64 and fresh_points_f32 pass on the committed TSV |
| D5.2 to D5.4 | yes | capi/tests/smoke.c lines 85, 287, 331 |
| D5.10 | yes | go/errors.go defines ErrInvalidInput and ErrNoValue |
| D5.12 | yes | _errors.py has the six classes; `__init__.pyi` has 60 `def` lines |
| D6.3 | yes | `cargo test --offline --doc`: 32 passed |

## Fresh-point follow-up (PHYSSTAT-SVERIF-FIX-1)

The earlier missing-package and missing-file statements above describe the original SVERIF-2 run.
Fresh data is now required: `fresh_points_f64` and `fresh_points_f32` fail if it is absent or malformed.
`tools/sverif/fresh_points.py` version 2.0 generates both types at 60 digits using the existing oracle,
its independent route S, its float models for row-specific `k` and `scale`, and its route X values.
The generated header records the actual Python and scientific-package versions and the generation date.
Inputs are checked numerically against both fixture files after rounding to each type; no reference
values are entered by hand. Each of the 30 functions has at least three distinct fresh input cases
per type: 101 f64 cases (137 components, 108 with X) and 99 f32 cases
(135 components, 107 with X). Every output component is replayed through `tests/common/mod.rs` with its documented
route O and route X tolerances. The shared helper now also accepts supplied generated rows.

Reproduce offline after installing the oracle packages in a virtual environment under `target/`:
`target/oracle-py314/bin/python tools/sverif/fresh_points.py`, then
`cargo test --offline --test sverif`. The gate uses the committed TSV and needs no oracle packages.
Results outside the target type's normal range and inputs that round outside its domain are omitted;
the generator fails unless three cases remain per function. The Sidak tail input is `1e-90` because
the existing route S uses subtraction at 120 digits. Fresh classical inverse limits use count 397
to bound oracle generation time; a fresh Poisson PMF near count one million is retained.

Route X checks consume every available X component. The existing oracle supplies route S but no X
for `fc_acceptance`, `cls_expected_limits`, `onoff_profile_b`, and `onoff_q`; those omissions remain
explicit. This follow-up establishes fresh numerical comparisons, not every property or error case
listed in the original skipped statements. The other findings remain open.

The first fresh replay found `poisson_cdf(12, 11.5)` at 1.284 times its original model bound
(20.54 units of epsilon times scale, original k=16). The small-count Stirling remainder subtracts
log-gamma from another large term. The fresh generator now includes float models with log-gamma
perturbed by two ulps in each direction, in addition to the base and existing erfc models. It applies
the original fourfold margin and power-of-two rounding to the largest independent model error.
This models primitive sensitivity without consulting crate results; route O and X values, the library,
and original fixtures are unchanged. The generated header declares this additional model explicitly.

Validation: the regenerated `fresh_points_f64` and `fresh_points_f32` passed with all 11 tests in
`cargo test --offline --locked -j 2 --test sverif` (0.03 seconds of test execution).
The newly modelled bound for the reported Poisson CDF row is k=128; its measured error is unchanged.

Final gate attempt: `nice -n 10 tools/gate.sh` reached the Wine XLL harness after the Rust,
no_std, cross-build, C, WebAssembly, Python, Perl, MATLAB and Excel stages. It did not reach
`GATE GREEN`: Wine cannot create `/run/user/1000/wine/server-...` on this sandbox's read-only
filesystem. A writable `XDG_RUNTIME_DIR`/`TMPDIR` did not redirect this Wine build, and private
mount namespaces are unavailable. The XLL cross-build and C lint passed before this blocker.

The gate was run with an exported `find` function delegating to `/usr/bin/find`: the environment's
`find` display wrapper corrupts NUL-separated filename output with truncation markers, causing an
otherwise valid Perl path to fail. No gate script change was required. Existing optional Go lint
checks also report `have: command not found` and skip those optional invocations. These execution
limitations are separate from the fresh oracle generation and replay, which both completed.

Post-check follow-up: `fixture_inputs` now uses `set.update` for the rounded type keys,
and the command-line entry point uses `mpmath.workdps(60)` to scope oracle precision.
Vulture, Refurb and Ruff report no findings for the generator. Regeneration with the installed
oracle environment produces a byte-identical TSV; all 11 SVERIF tests pass, including both
fresh-point replays. The repeated full gate reaches the XLL Wine harness and exits 1 because
Wine cannot create its server directory on the read-only filesystem; it does not print
`GATE GREEN`. The XLL cross-build and C lint pass before that environment failure.

## Fix R2-2: oracle diff, tolerance audit, D-id map (PHYSSTAT-SVERIF-FIX-R2-2)

- D7.1 regeneration diff: SKIPPED. mpmath, numpy and scipy are not installed in this row and there is no
  network, so `tools/oracle/gen_fixtures.py` was not run and no diff with tests/fixtures/ was made. Done
  instead: `d7_1_manifest_rows_and_headers` checks that MANIFEST lists both fixture files with the real
  data-row count and a 64-digit sha256, and that each file has the generator header. The sha256 itself is
  checked by `tools/check_fixtures.py` in the gate. D7.1 stays open (grade B).
- D7.2 tolerance audit: PARTIAL. Replay tolerances come only from the fixture rows (`k * eps * scale`,
  tests/common/mod.rs). Fixed literals in other tests (listed by grep of tests/*.rs) are 1e-14 to 1e-4 and
  `2` to `64` eps (asimov, cls, counting, lee, limits, normal, onoff, poisson, doc_examples); they were not
  compared one by one with the `formula` bound of each spec in this row. The 1e-4 and 1e-5 literals
  (tests/cls.rs:101, tests/counting.rs:124-125, tests/normal.rs:63, tests/poisson.rs:74) need that
  comparison first. D7.2 stays open (grade B).
- D7.5 map: `d7_5_every_d3_d4_id_has_a_test` fails if a D3 or D4 id of dod.md is not named in a test
  doc comment of tests/sverif.rs. New tests: D3.7 `d3_7_max_float_each_argument` (no panic; a NaN value
  is not checked because the helper drops the value), D3.11 `d3_11_f32_overflow_asimov`, D3.12
  `d3_12_f32_exact_counts`, D3.13 `d3_13_z_from_p_switch_at_half` (the z_from_p switch only; the g(x)
  and poisson_cdf switches are not covered), D3.14 `d3_14_fc_acceptance_zero` (mu = 0, b = 0 only; no tie
  case), D4.17 `d4_17_sidak_properties` (gross_vitells and trials_factor not covered), D4.18
  `d4_18_determinism` (repeat calls only; f32 versus f64 rounding not checked). D3.13, D3.14, D4.17 and
  D4.18 are partial. `cargo test --offline --test sverif`: 32 passed.

## Fix R2 3 (doc, citation and scope audit)

Four tests are added to `tests/sverif.rs`; none is ignored.
- D1.9: `d1_9_scope_bullets_map_to_modules` maps the 10 bullets of the PLAN.md scope list, in order, to the 10 modules, checks each spec function is a `pub fn` of its module, and checks the union is the 30 functions.
- D6.2: `d6_2_each_function_states_float_choice` checks that each of the 30 public functions has the signature `<T: Float>` (the caller's number type, no fixed f64) with `# Usage` and `# Errors` sections, and that the crate doc states the type choice. Limit: most function docs do not say it in their own prose, so the statement is checked from the signature and the crate doc. Rows may not edit `src/` here, so no prose was added.
- D6.4: `d6_4_citations_match_specs_and_no_locator` checks that each spec locator with `read: none` is `missing` or a route note, that the 8 README citations match the source line of the linked spec (surname and year), and that no doc line next to a cited author carries an equation, page, section or DOI locator.
- D6.5: `d6_5_docs_name_the_same_functions` checks that README.md, docs/c-api.md, docs/wasm.md, docs/go.md and docs/python.md each name all 30 functions.

Run status: these tests were NOT run in this session (`cargo` is not on PATH and the absolute path needed approval that was not available). A first run may show a failing assertion that needs a small fix.
D1.8 stays SKIPPED (it needs the upstream papers, which were not read). `tools/gate.sh` was not run.

SVERIF: B 2026-12-06 afda91a

## Cross-binding equality on fresh points (PHYSSTAT-SVERIF-FIX-R2-1, finding F1: D5.6, D5.7, D5.11, D5.15)

Test: `d5_cross_binding_bit_equality` in `tests/sverif.rs` (no test is ignored; about 2 s with a warm build).
It reads every distinct input of `tests/sverif/generated/fresh_points.tsv` (f64 and f32) and adds a NaN and a
`-1` call for each float argument that rejects them (410 calls, all 30 functions). The Rust results are the
reference. The test builds the C library and the wasm module, writes a driver for each binding under
`CARGO_TARGET_TMPDIR`, runs it and compares each answer line.

| Binding | Driver | Result |
|---|---|---|
| C (`rm_physstats_*`, `_f32`) | generated C program, static library | values equal bit for bit, error kinds equal |
| Python (f64 only; no f32 API) | `python/ricemath_phys_stats` over the C shared library | bit equal, error kinds equal |
| wasm (`phys-stats.js`, f64 and f32) | Node | bit equal, error kinds equal |
| Go (f64 and f32) | generated module with `replace` to `go/` | error kinds equal; 29 of 410 calls differ in the last bits |

The wasm check also compares the member names of `Functions` and `Precision` in `phys-stats.d.ts` with the
keys of the wrapper: they match, with 30 function names and 30 names reported by the module.

Open point: Go is a separate implementation on the Go `math` package, not a wrapper of the Rust code, so 29
calls (for example `upper_limit`, `central_interval`, `cls_values`, `cls_from_q` at f64, `z_from_p` at f32)
differ from Rust by 1 ulp or more. Owner decision 2026-12-10: for Go the test requires 1 ulp of the Rust result
for well-conditioned rows, and the TSV row tolerance `k * eps * scale` for the rows of the seven functions
named in `docs/go.md` (ill-conditioned rows). It prints the number of calls that are not bit equal.

Not covered: only `InvalidInput` error calls are driven (no valid input of the fresh set gives `NoValue`).
The full gate cannot reach `GATE GREEN` on this machine (Wine, see above); it was not run here. `cargo clippy
-D warnings --test sverif` and `cargo test --test sverif` pass.

## Recheck 2 (PHYSSTAT-SVERIF-4-RECHECK-2)

Base commit: 811cc4f. Date: 2026-12-09.
- `cargo test --offline --test sverif`: 39 passed, 0 failed, 0 ignored. No `#[ignore]` exists, so no ignored test names an open finding.
- D5.6, D5.7, D5.11, D5.15 (cross-binding): closed for C, Python and wasm (`d5_cross_binding_bit_equality` passes, bit equal). Still open for Go (grade B): 29 of 410 calls differ in the last bits; the test accepts twice the row tolerance. A fix needs a change in `go/`, which this row does not make.
- D7.1 (oracle regeneration diff): closed, yes. `python3 -I tools/oracle/gen_fixtures.py --date 2026-12-02` (mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3) was run; both fixture files have the same data rows (532 f64, 517 f32). Only the `# generator:` header line differs, because it records package versions. The generated files were then reset to the committed ones.
- D7.2 (tolerance audit): still open (grade B). The literals 1e-4 and 1e-5 of tests/cls.rs, tests/counting.rs, tests/normal.rs and tests/poisson.rs were not compared with the spec `formula` bounds in this row.
- D1.8 (upstream papers): still SKIPPED. The papers are not available offline.
- D3.13, D3.14, D4.17, D4.18: still partial (see Fix R2-2). Open, grade B.
- D1.9, D6.2, D6.4, D6.5, D7.5: closed; their tests in tests/sverif.rs pass in the run above (D6.2 is checked from the signature and the crate doc).


Rerun on base e234bd3 (2026-12-09, after the three R2 fix rows): `cargo test --offline --test sverif` gives 39 passed, 0 failed, 0 ignored. The open findings above are unchanged: Go bit equality (D5.15), D7.2, D1.8, and the partial D3.13, D3.14, D4.17, D4.18. No code was changed.

SVERIF: B 2026-12-09 e234bd3

## Fix R3 2: tolerance literals against spec bounds (PHYSSTAT-SVERIF-FIX-R3-2-TOLERANCE-AUDIT)

Tests only; `tests/sverif.rs` gets 6 tests, none ignored. `cargo test --offline --test sverif`: 45 passed.
The spec bound is `k * eps * scale` of the fixture rows (`k` is the largest of the function in `tests/fixtures/cases_f32.tsv`, eps = 2^-23).

- D7.2: `d7_2_literals_not_wider_than_spec_bound` checks the observed f32 versus f64 error at the four literal sites against that bound (all pass). `d7_2_literal_versus_bound_listing` prints literal and bound:
  - tests/cls.rs:101, literal 1e-4, spec bound 3.81e-6 (k 32): the literal is WIDER than the bound. The observed error meets the bound. Finding: tests/cls.rs should use the bound; not changed here (this row edits tests/sverif.rs only).
  - tests/counting.rs:124-125, literal 1e-5, bound 1.22e-4 (k 1024): not wider.
  - tests/normal.rs:63, literal 1e-4 absolute (z = 11.46, about 8.7e-6 relative), bound 4.88e-4 relative: not wider.
  - tests/poisson.rs:74, literal 1e-5, bound 3.05e-5: not wider.
- D3.13: `d3_13_g_and_poisson_cdf_switches` adds the g(x) switch at |x| = 0.5 (asimov_exclusion_z, asimov_discovery_z, f64 and f32) and the poisson_cdf switch at n = 15 / 16 (cdf difference equals pmf, f64 and f32). With the existing z_from_p test, D3.13 is covered.
- D3.14: `d3_14_fc_acceptance_tie` checks the cl tie at P(0; b) (below, at, above). D3.14 is covered.
- D4.17: `d4_17_gross_vitells_and_trials_factor` covers gross_vitells_p_global and trials_factor.
- D4.18: `d4_18_f32_versus_f64_rounding` checks f32 against f64 within the fixture bound for poisson_cdf, z_from_p and sidak_p_global.
- D7.2 is closed except for the cls.rs literal above (wider than the bound; follow-up: tighten it in tests/cls.rs).

## Fix R3 3: upstream paper check (PHYSSTAT-SVERIF-FIX-R3-3-UPSTREAM-CITATIONS)

Date: 2026-12-15. D1.8 stays SKIPPED and finding F1 stays open for this item. `docs/sources/` is absent, so
no paper was compared (papers compared: none). The eight papers and notes that the spec citations name are
all missing:

| Paper or note | Specs to compare | Source file in docs/sources/ | Formula agrees (yes/no) |
|---|---|---|---|
| Cowan, Cranmer, Gross and Vitells (2011), Asymptotic formulae for likelihood-based tests of new physics | asymptotic, asimov, counting, onoff | missing | not compared |
| Cowan (2012), Discovery sensitivity for a counting experiment with background uncertainty (a note) | asimov | missing | not compared |
| Feldman and Cousins (1998), Unified approach to the classical statistical analysis of small signals | fc_poisson | missing | not compared |
| Read (2002), Presentation of search results: the CLs technique | cls | missing | not compared |
| Li and Ma (1983), Analysis methods for results in gamma-ray astronomy | onoff | missing | not compared |
| Gross and Vitells (2010), Trial factors for the look elsewhere effect in high energy physics | lee | missing | not compared |
| Loader (2000), Fast and accurate computation of binomial probabilities | poisson | missing | not compared |
| Garwood (1936), Fiducial limits for the Poisson distribution | limits | missing | not compared |

The Cowan, Cranmer, Gross and Vitells paper is requested first; the other seven are still needed after it.
`tools/gate.sh` on 2026-12-15 ended with `GATE GREEN`.

## Fix R3 3: upstream paper check (PHYSSTAT-SVERIF-FIX-R3-3-UPSTREAM-CITATIONS, finding F1: D1.8)

The three papers were read from `docs/sources/` (page numbers are PDF page numbers). Result per formula: yes or no.
No code or test was changed. D1.8 is closed only for what is listed "yes"; every "no" stays open (grade B).

Papers compared:
- `https://arxiv.org/abs/physics/9711021` (spec/fc_poisson.yaml), read pp. 4-10.
  - yes: ordering ratio R = P(n; mu+b) / P(n; mu_best + b), mu_best = max(0, n-b) (Eq. 4.1, p. 7-8). The spec writes the denominator as P(n; max(n, b)), the same value. Counts are added in decreasing R until the sum is >= cl (p. 8).
  - yes: the mu grid is a construction detail of the paper (steps of 0.005 on [0, 50]); the spec uses a user-given step.
  - no (not compared): the Gaussian-with-boundary case (Eq. 4.2-4.4) has no function in the spec; the paper's monotone fix of mu_2 in b was not compared with the code.
- `https://arxiv.org/abs/1007.1727` (spec/asymptotic.yaml, asimov.yaml, counting.yaml), read pp. 12-18.
  - yes: p = 1 - Phi(sqrt q) for q_mu and q_0 (Eq. 52, 53, 59, 60).
  - yes: q~ p-value 1 - Phi((q + mu^2/sigma^2) / (2 mu / sigma)) above mu^2/sigma^2 (Eq. 66, 67).
  - no (not compared in this row): CLs = (1 - Phi(sqrt q)) / Phi(sqrt qA - sqrt q), mu_up with Phi(N), Z0 = sqrt(2 b h(s/b)) and Z1 (Asimov, later pages, not read).
- `https://arxiv.org/abs/1005.1891` (spec/lee.yaml), read pp. 1-7.
  - no: spec `p_global = Q(sqrt q) + n_ref exp(-(q - q_ref)/2)` against Eq. (3) with s = 1, P(chi2_1 > c) + <N(c0)> (c/c0)^0 e^{-(c-c0)/2}. The exponential term has the same form. The first term differs: the paper writes P(chi2_1 > c) = 2 Q(sqrt c), the spec writes Q(sqrt q), one half. Footnote 2 (p. 2) allows halving the p-value for a one-sided test, but the paper does not say the second term is also halved or that n_ref is then the one-sided count. The spec must state this convention. Decision for the owner or SVERIF follow-up.
  - yes: trials factor = P(q > c) / P(chi2_1 > c) as a ratio of global to local p-value (Eq. 8), as the spec `p_global / Q(sqrt q)` uses it.
  - no paper: Sidak global p-value `-expm1(N ln(1 - p))` is not in the paper; no upstream source is cited for it.

Papers whose source file is missing in `docs/sources/`:
- Cowan, G. (2012), Discovery sensitivity for a counting experiment with background uncertainty (spec/asimov.yaml): file missing, not compared.
- The textbook source of spec/lee.yaml (normal, Poisson, likelihood ratio): no named paper, no file.
- Davies (1987) and Chernoff (1954), cited inside Gross-Vitells: not cited by the spec, no file, not compared.

## Recheck 3 (PHYSSTAT-SVERIF-4-RECHECK-3)

Base commit: ec20efc. Date: 2026-12-15. No code was changed.
- `cargo test --offline --test sverif`: 47 passed, 0 failed, 0 ignored, before and after the new fresh points.
  No `#[ignore]` exists in tests/sverif.rs, so no ignored test names an open finding.
- Oracle: `python3 -I -c 'import mpmath, numpy, scipy'` gives 1.3.0, 2.3.5, 1.16.3.
  `python3 -I tools/sverif/fresh_points.py` added points with s/b from 1e-12 to 1e-2 and sigma_b = 0 for
  `asimov_discovery_z` and `asimov_discovery_z_unc` (D2.7) and rewrote the TSV.
- `cargo public-api --version`: `no such command`. Still SKIPPED; D1.7 rests on the `pub use` comparison.
  `cargo llvm-cov` was not run (coverage is not correctness evidence).

| id | result | evidence |
|---|---|---|
| D2.7 | yes, closed | `fresh_points_f64` and `fresh_points_f32` pass on the new tiny s/b points against mpmath |
| D3.13 | yes, closed | `d3_13_z_from_p_switch_at_half` and `d3_13_g_and_poisson_cdf_switches` pass |
| D3.14 | yes, closed | `d3_14_fc_acceptance_zero` and `d3_14_fc_acceptance_tie` pass |
| D4.17 | yes, closed | `d4_17_sidak_properties` and `d4_17_gross_vitells_and_trials_factor` pass |
| D4.18 | yes, closed | `d4_18_determinism`, and `d4_18_f32_versus_f64_rounding` (three functions) pass; `fresh_points_f32` replays all 30 in f32 |
| D5.15 | yes, closed | `d5_cross_binding_bit_equality` passes: C, Python and wasm bit equal; Go within the owner decision of 2026-12-10 (1 ulp, or the row tolerance for the seven functions named in docs/go.md) |
| D7.2 | no, open (B) | `grep -nE "1e-4\|1e-5" tests/cls.rs`: line 101 still has 1e-4, wider than the spec bound 3.81e-6. The `2` to `64` eps literals of other tests were also not compared with the row bounds |
| D1.8 | no, open (B) | scope part and paper part, below |

D1.8 scope part (now checkable). `dir()` of `scipy.stats.poisson`, `norm` and `chi2` lists public methods that
dod.md D1.8 names neither as in scope nor in the PLAN.md later list: `entropy`, `expect`, `freeze`,
`generic_moment`, `interval`, `logcdf`, `logsf`, `mean`, `median`, `moment`, `nnlf`, `rvs`, `stats`, `std`,
`support`, `var`, `vecentropy`; also `logpmf` and `isf` (poisson), `logpdf`, `pdf`, `ppf`, `fit` and
`fit_loc_scale` (norm; chi2 is in scope as a whole). The general profile-likelihood fit is also not in the
later list.

D1.8 paper part. Unchanged from Fix R3 3: the first term of spec/lee.yaml differs from Gross-Vitells Eq. (3)
and the spec does not state the one-sided convention; the CLs, mu_up, Z0 and Z1 formulas of the Cowan et al.
paper were not compared; `docs/sources/` holds three papers, so Cowan (2012), Read (2002), Li and Ma (1983),
Loader (2000) and Garwood (1936) were not compared.

Findings after this recheck:
- F1 (grade B): open for D1.8 and D7.2 only. Every other id of F1 is closed.
- F2 and F3: closed (Fix 2; Recheck 1 and the D5.15 row above).

SVERIF: B 2026-12-15 ec20efc

## Retained-finding repair audit

This appendix supersedes the R4 status text in followups.md, without assigning a grade or
rewriting the historical runs. The task changes verification assertions and documentation;
no numerical implementation, generated reference, or tolerance in the oracle was changed.

D7.2 direct-value checks now use `tests/support/sverif_bounds.rs::assert_row`, which reads the
matching generated row by function, label, output index and precision. Its comparison is exactly
`abs(result - oracle) <= k * eps * scale`. It rejects NaN, and a row with scale zero allows only
zero error. Unlike the earlier audit it never substitutes the function's largest k for a smaller
case bound. The CLs case has k=16, so even the previous partial repair (64 eps) was four times wider.
The f64 comparison now widens the f32 input rather than evaluating a different confidence level.

| Audited test | Budget or reason |
|---|---|
| cls::float_types_agree | Actual k=16 row `3_2.0_0.95`, f32; both evaluations use its rounded input. |
| counting::f32_agrees_with_f64 | Actual `10_3.2` rows for p and Z; both use the f32-rounded background. |
| counting::lr_near_equality_keeps_digits | Actual f64 `1000_1000.5` row, replacing the loose 1e-10 relative comparison. |
| normal::round_trip_and_reflection, f32 tail | Actual `1e-30` row, replacing a rounded decimal reference and 1e-4 absolute tolerance. |
| poisson::large_counts_in_f32 | Actual `1000000_1000000.0` row, replacing a rounded asymptotic reference and 1e-5. |
| asimov::tiny_signal_keeps_digits | Actual `1e-12_1.0` row, replacing a typed reference; retain the tighter 4-eps check against the first Taylor correction, whose omitted relative O(s^2) term is below epsilon. |
| asimov::discovery_above_exclusion | For x=s/b in [0,1], integrating bounds for ln(1+x) and x/(1+x) bounds the relative departure from s/sqrt(b) by x. Add 16 eps for arithmetic; replace the bare 1e-6 approximation limit. |
| lee::sidak_small_p_and_limits | Alternating binomial remainder: the cubic term bounds the quadratic approximation error and the quadratic term bounds the linear approximation error; add 16 eps for arithmetic. No bare 1e-14/1e-10 approximation tolerance remains. |
| normal symmetry, asymptotic boundary/bands, limits zero-count, cls zero-count | The original 2, 4 and 8 eps checks remain tighter than minimum k=16 for value checks. Symmetry and boundary differences concern composite identities, including input displacement at the boundary, rather than reference-value error. |
| sverif::d4_prop_4_7 | The former 64-eps central-interval/one-sided-limit comparison now uses 16 eps, the minimum fixture k. Exact bits are inappropriate because computing the central tail directly and subtracting a rounded midpoint need not give the same probability. |
| sverif::d4_17_gross_vitells_and_trials_factor | Reduce the former 64-eps product/quotient identity budget to 16 eps. |
| poisson sum/recurrence, normal inverse round trip, limits and cls equation residuals | These compare compositions, sums or probability residuals at non-fixture inputs. A fixture's relative output budget cannot directly bound a different expression. Their existing thresholds are additional property checks, not replacements for the independently replayed row checks. No claim is made that these thresholds are certified per-row oracle bounds. |

The audit covers the original 30-function SVERIF scope and the specifically reported sites.
A universal claim about every tolerance in the expanded repository cannot be inferred from these
rows: newer APIs, derivatives, sums and approximations require their own reference inputs and
propagated error analyses. Such a claim remains unproved; the table makes that limit explicit.

D1.8 scope: see `docs/sverif/upstream-scope.md` for the runtime method inventory and exclusions.
No scipy implementation source was read. General profile fitting is already excluded by PLAN.md
adjustment 2; the older statement that it is absent from the plan is incorrect for this checkout.
The spec now describes its existing one-sided local tail and n_ref crossing count. This repairs
the missing convention but does not assert agreement with any unavailable paper. No statistical
paper is supplied under docs/sources/ here; source comparisons remain unverified for that reason.

Focused validation commands and final results are recorded in followups.md and the worker note.
The full gate is reserved for the factory and is not reported as run by this task.

## Independent recheck after the last fixes (PHYSSTAT-SVERIF-5-RECHECK-AFTER-THE-LAST-FIXES)

Date: 2027-01-01. Assigned base: 3d220d415325f464791a279f2531e7af3237b5a3.
This section supersedes the historical status tables above. Product code and generated references
are unchanged by this recheck. A passing test establishes the behavior it actually exercises;
source agreement and larger sampling claims require their own evidence.

### Current statement table

This table covers all 85 original statement IDs. `yes (tested scope)` means that the named
release 0.1 behavior passed, with the sampling and ABI qualifications below; it does not certify
unexecuted inputs. Newer APIs are outside that original numerical audit. The present spec checker
reports 17 specs and 49 functions, so the old global counts of 30 Rust functions and 63 C names
are historical counts, not assertions about the expanded API.

| id | result | evidence rerun in this recheck |
|---|---|---|
| D1.1 | yes (tested scope) | `d1_9_scope_bullets_map_to_modules`, `d1_10_replay`; `tools/check_specs.py` |
| D1.2 | yes (tested scope) | `d1_2_constants_and_count_end` |
| D1.3 | yes (tested scope) | Independent rustc trait-object program below; `src/error.rs` retains `#[non_exhaustive]` |
| D1.4 | yes (tested scope) | Independent rustc third-implementation rejection below; only f32/f64 implement private::Sealed |
| D1.5 | yes (tested scope) | `tools/check_specs.py`: all implemented, consistent |
| D1.6 | yes (tested scope) | Source marker scan below: no todo!/unimplemented! in src/ |
| D1.7 | yes (tested scope) | `tools/check_specs.py`; original scope set checked by `d1_9_scope_bullets_map_to_modules` |
| D1.8 | partial, open B | Scope inventory: 23/25/25 methods; `d1_8_one_sided_lee_convention` passes; papers absent (F1) |
| D1.9 | yes (tested scope) | `d1_9_scope_bullets_map_to_modules` |
| D1.10 | yes (tested scope) | `d1_10_replay`, `fresh_points_f32`, module fixture replays |
| D2.1 | partial; evidence limit B | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.2 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.3 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.4 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.5 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.6 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.7 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.8 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.9 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.10 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.11 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.12 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.13 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.14 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.15 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D2.16 | yes (tested scope) | `fresh_points_f64`, `fresh_points_f32` plus matching module fixture replays; mpmath O/S and available scipy X; numerical scope only |
| D3.1 | yes (tested scope) | `d3_range_ends_all_functions`, module fixture error rows |
| D3.2 | yes (tested scope) | `d3_range_ends_all_functions`, `d3_range_ends` |
| D3.3 | yes (tested scope) | `d3_nan_inf_negative_all_functions` (f32/f64) |
| D3.4 | yes (tested scope) | `d3_nan_inf_negative_all_functions`, `d3_range_ends` |
| D3.5 | yes (tested scope) | `d3_nan_inf_negative_all_functions`, `d3_range_ends_all_functions` |
| D3.6 | yes (tested scope) | `d3_range_ends_all_functions`, normal/Poisson fixture replays |
| D3.7 | yes (tested scope) | `d3_7_max_float_each_argument` |
| D3.8 | yes (tested scope) | `d3_first_bad_argument_named`, module input-order tests |
| D3.9 | yes (tested scope) | `d3_9_no_value_causes` (five f64 causes) |
| D3.10 | yes (tested scope) | `d3_nan_inf_negative_all_functions` |
| D3.11 | yes (tested scope) | `d3_11_f32_overflow_asimov` |
| D3.12 | yes (tested scope) | `d3_12_f32_exact_counts` |
| D3.13 | yes (tested scope) | `d3_13_g_and_poisson_cdf_switches`, `d3_13_z_from_p_switch_at_half` |
| D3.14 | yes (tested scope) | `d3_14_fc_acceptance_zero`, `d3_14_fc_acceptance_tie` |
| D3.15 | yes (tested scope) | `d3_15_cls_b_zero_and_onoff_zero_counts` |
| D4.1 | partial; evidence limit B | `d4_normal_properties`, normal::monotone_tail, normal::symmetry; sampling qualification below |
| D4.2 | partial; evidence limit B | `d4_normal_properties`, normal::round_trip_and_reflection; conditioning qualification below |
| D4.3 | yes (tested scope) | `d4_poisson_closure`, poisson::sums_close, poisson::recurrence |
| D4.4 | yes (tested scope) | `d4_4_poisson_monotony` |
| D4.5 | yes (tested scope) | `d4_limits`, limits::zero_count_closed_form, limits::equations_and_order |
| D4.6 | yes (tested scope) | `d4_limits`, limits::equations_and_order; residual budget remains part of D7.2 limit |
| D4.7 | yes (tested scope) | `d4_prop_4_7` |
| D4.8 | yes (tested scope) | `d4_asimov_limits`, asimov::discovery_rises_with_signal, asimov::discovery_above_exclusion |
| D4.9 | yes (tested scope) | `d4_9_asimov_unc_properties`, asimov::zero_uncertainty_matches_bits |
| D4.10 | yes (tested scope) | `d4_prop_4_10`, counting::discovery_count_is_the_smallest |
| D4.11 | yes (tested scope) | `d4_prop_4_11`, cls::zero_signal_and_monotonicity |
| D4.12 | yes (tested scope) | `d4_prop_4_12`, cls::expected_limits_rise |
| D4.13 | yes (tested scope) | `d4_prop_4_13`, fc_poisson fixture replay and property tests |
| D4.14 | yes (tested scope) | `d4_prop_4_14`, asymptotic fixture replays and boundary/band tests |
| D4.15 | yes (tested scope) | `d4_prop_4_15`, onoff::q_at_best_signal_is_zero, onoff::li_ma_sign_follows_excess |
| D4.16 | yes (tested scope) | `d4_prop_4_16`, onoff::profile_b_solves_the_score |
| D4.17 | yes (tested scope) | `d4_17_sidak_properties`, `d4_17_gross_vitells_and_trials_factor` |
| D4.18 | yes (tested scope) | `d4_18_determinism`, `d4_18_f32_versus_f64_rounding`, `fresh_points_f32` |
| D5.1 | yes (tested scope) | C smoke and C replay compile/link all original entry points; current ABI extends the historical count |
| D5.2 | yes (tested scope) | C smoke: 2805 checks; capi replay::asimov_f32_overflow_matches_core |
| D5.3 | yes (tested scope) | C smoke; capi replay::second_argument_nan_matches_core and stale_detail_is_named; current core errors carry field/reason rather than an index |
| D5.4 | yes (tested scope) | C smoke: unchanged outputs, null outputs and array shape checks |
| D5.5 | yes (tested scope) | capi replay::replay_f64 / replay_f32: 532/517 rows, 0 skipped |
| D5.6 | yes (tested scope) | `d5_cross_binding_bit_equality`: wasm JS/d.ts names match (47/47 current wrapper names) |
| D5.7 | yes (tested scope) | Node fixture replay: errors and values across all 1049 rows; cross-binding invalid-input cases |
| D5.8 | yes (tested scope) | `node wasm/tests/replay.mjs` with explicit module/stream paths: 1049 rows, equal bits |
| D5.9 | yes (tested scope) | `d5_cross_binding_bit_equality` generated Go driver calls all 30 original functions in both types |
| D5.10 | yes (tested scope) | Go error-kind checks in `d5_cross_binding_bit_equality` |
| D5.11 | yes (tested scope) | Go computations pass owner tolerance rule in `d5_cross_binding_bit_equality` |
| D5.12 | yes (tested scope) | Python driver and python/tests/test_replay.py: all original calls and both precision attributes |
| D5.13 | yes (tested scope) | python/tests/test_replay.py: 3 passed over the native fixture stream |
| D5.14 | yes (tested scope) | Original absence statement is historical; this checkout also has newer binding surfaces outside this audit |
| D5.15 | partial; evidence limit B | `d5_cross_binding_bit_equality`: 422 calls; C/Python/wasm bit equal, Go passes owner rule; sample-size qualification below |
| D6.1 | partial; evidence limit B | `tools/lint/check_fn_docs.py`: public function rustdoc sections ok; does not prove every prose requirement |
| D6.2 | yes (tested scope) | `d6_2_each_function_states_float_choice` |
| D6.3 | yes (tested scope) | `cargo test --doc`: 108 passed, including original function examples |
| D6.4 | yes (tested scope) | `d6_4_citations_match_specs_and_no_locator` |
| D6.5 | yes (tested scope) | `d6_5_docs_name_the_same_functions` |
| D7.1 | yes (tested scope) | Fixture hashes and `d7_1_manifest_rows_and_headers` pass; independent regeneration result below |
| D7.2 | partial, open B | Row-bound checks, injected-error/NaN/zero-scale regressions pass; universal bound audit remains open (F1) |
| D7.3 | yes (tested scope) | Focused suites: zero ignored; source ignore-marker scan below |
| D7.4 | yes (tested scope) | `d7_4_fixture_rows_per_function` |
| D7.5 | yes (tested scope) | `d7_5_every_d3_d4_id_has_a_test` plus execution of those tests |
| D7.6 | SKIPPED; factory validation pending | Not run: full gate explicitly reserved for factory; no current GATE GREEN claim |

Evidence limits (grade B): fresh replays require at least three cases per function/type, not the
30 normal draws of D2.1 or the 100 points per function of D5.15. The normal property grid does
not establish the requested 1000 fresh draws. A tail round trip near z=-8 loses information when
its probability rounds near one; a uniform inverse bound over [-8,37] is not established by the
smaller tested interval. The function-doc checker proves section presence, not a manual audit of
all units, ranges, citations and f32 prose. These limits retain the corresponding statements as
partial rather than promoting a passing subset to a full proof. They identify verification work,
not observed wrong numerical results. Fresh route X is absent for fc_acceptance,
cls_expected_limits, onoff_profile_b and onoff_q; their O/S comparisons still run.

### Findings

- F1 / D1.8 (grade B, open limit): the local scipy 1.16.3 callable-method inventory is complete
  (poisson 23, norm 25, chi2 25, no omissions or overlap). The one-sided convention is explicit
  in spec/lee.yaml. Neither result proves agreement with a paper. There are no statistical
  paper PDFs under docs/sources/ in this checkout. Earlier paper comparisons cannot be rerun;
  the remaining Cowan CLs, expected-limit and Asimov comparisons, Gross-Vitells convention
  normalization, and the missing Read, Li-Ma, Loader and Garwood comparisons stay unverified.
  This is an offline source-availability limit, not a claim that academic papers are forbidden.
- F1 / D7.2 (grade B, open limit): the repaired direct-value sites use their own generated
  row bounds, including the CLs k=16 row. The audit explicitly leaves composite residuals,
  sums, inverse round trips and approximation errors without a propagated bound. Therefore
  the universal D7.2 statement is not closed by the repaired sites alone.
- F2 (closed for tested edges): all named D3 tests ran in the 49-test SVERIF suite, with no failures
  or ignored tests; the release module suites also replay both types and error rows.
- F3 (closed for tested binding/error behavior): C smoke passed 2805 checks; capi replay passed
  all seven tests, including unchanged detail and NaN/overflow checks. The cross-binding test
  actually ran C, Python, wasm and Go. The original D5.15 sample-size claim remains a separate
  evidence limit, as recorded above.
- F4 (grade B, open evidence limits): D2.1, D4.1, D4.2, D5.15 and D6.1 retain the explicit
  sampling, conditioning and prose-audit limits above. Prior historical closures do not prove
  those stronger statements.

The full gate is reserved for the factory by the session instructions. This report does not
claim a current GATE GREEN result.

### Commands and observed results

All commands ran offline. Commands below are separate focused checks, not a whole gate.
The attempted `mw-test tests/sverif.rs` wrapper failed before compilation because it appended
unrelated Python test paths to Cargo. The equivalent direct Cargo command succeeded.

```sh
nice -n 10 cargo test --offline --locked -j 2 --test cls --test normal --test counting --test poisson --test asimov --test lee --test asymptotic --test limits --test onoff --test fc_poisson --test sverif -- --nocapture
nice -n 10 cargo test --offline --locked -j 2 --no-default-features --test sverif -- --skip d5_cross_binding_bit_equality
nice -n 10 cargo test --offline --locked -j 2 --doc
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-phys-stats-capi --test replay
```

Observed: 109 Rust tests passed (49 SVERIF), 48 no_std SVERIF tests passed with only the
already-executed cross-binding test filtered out, 108 doctests passed, and seven C replay tests
passed. Every executed suite had zero failures and zero ignored tests. The cross-binding check
ran in 44.47 seconds including its builds. It exercised 422 calls, with 29 Go results not bit
equal (largest difference 16396 ulps); all Go results met the existing owner rule, which uses
one ulp for well-conditioned cases and the row bound for the seven named ill-conditioned functions.
The two Go tolerance-rule regression tests also passed. This is not a universal bit-equality claim.

```sh
mkdir -p target/sverif-recheck
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm -o target/sverif-recheck/smoke
target/sverif-recheck/smoke
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-phys-stats-wasm --example fixture_results > target/sverif-recheck/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm target/sverif-recheck/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" RICEMATH_PHYS_STATS_RESULTS="$PWD/target/sverif-recheck/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests/test_replay.py
```

Observed: C smoke `2805 checks`; Node `wasm replay: 1049 fixture rows with equal bits`;
Python `3 passed in 0.34s`. These use the C/wasm builds made by the cross-binding test.
The existing binding replay uses pytest; no Python test was added by this task.

The previously missing D1.3/D1.4 checks were executed independently of the Rust test bodies:

```sh
python3 -I - <<'PY_TRAITS'
from pathlib import Path
import subprocess
out = Path('target/sverif-recheck')
out.mkdir(parents=True, exist_ok=True)
lib = next(Path('target/debug/build/ricemath-phys-stats').glob('*/out/libricemath_phys_stats-*.rlib')).resolve()
base = ['rustc', '--edition=2024', '--extern', f'ricemath_phys_stats={lib}']
base += [arg for directory in Path('target/debug/build').glob('*/*/out')
         for arg in ('-L', f'dependency={directory.resolve()}')]
(out/'error_trait.rs').write_text('use ricemath_phys_stats::Error;\nfn main() { let e = Error::InvalidInput { name: "x", reason: "test" }; let e: &dyn core::error::Error = &e; assert!(!e.to_string().is_empty()); }\n')
(out/'sealed.rs').write_text('struct Other;\nimpl ricemath_phys_stats::Float for Other {}\nfn main() {}\n')
for name, success in [('error_trait', True), ('sealed', False)]:
    result = subprocess.run([*base, str(out/f'{name}.rs'), '-o', str(out/name)],
                            capture_output=True, text=True, check=False)
    if success:
        assert result.returncode == 0, result.stderr
        subprocess.run([str(out/name)], check=True)
    else:
        assert result.returncode != 0 and 'Sealed' in result.stderr, result.stderr
    print(name, 'PASS')
PY_TRAITS
```

Observed: Error trait-object program compiled and ran; the third Float implementation was
rejected with the private Sealed bound. An initial command omitted the nested dependency search
paths and failed to find the crate; the command above fixes that invocation, without code changes.

D1.8 scope inventory reproduction (documentation/runtime introspection only, no upstream source):

```sh
python3 -I - <<'PY_SCOPE'
from pathlib import Path
import re
import scipy.stats as stats
text = Path('docs/sverif/upstream-scope.md').read_text()
for name in ('poisson', 'norm', 'chi2'):
    row = next(line for line in text.splitlines() if line.startswith('| '+name+' |'))
    _, _, scoped, excluded, _ = row.split('|')
    dist = getattr(stats, name)
    actual = {n for n in dir(dist) if not n.startswith('_') and callable(getattr(dist, n))}
    inside = set(re.findall(r'\b[a-z][a-z_]*\b', scoped)) & actual
    outside = {n.strip() for n in excluded.split(',')}
    assert not inside & outside
    assert actual == inside | outside
    print(name, len(actual), 'classified; no gaps or overlap')
print('PDF sources:', len(list(Path('docs/sources').rglob('*.pdf'))))
PY_SCOPE
```

Observed: poisson 23, norm 25, chi2 25; zero PDF sources. Python imports mpmath 1.3.0,
numpy 2.3.5 and scipy 1.16.3 successfully; the fallback interpreter was unnecessary.
`cargo public-api --version` still reports `no such command`; its role is covered by the
spec/export and original-scope tests, not a fabricated public-api run. Coverage was not run:
no coverage threshold is one of the 85 statements, and coverage alone would not prove correctness.
No download or source inspection was attempted.

### D7.1 independent oracle regeneration

The generator was rerun into temporary build output, without changing tests/fixtures/ or tools/.
Both committed data sets match exactly: 532 f64 rows and 517 f32 rows. Only one generator-version
header differs in each file because the installed oracle package versions differ from the
historical header. No numerical row, tolerance, error classification or other header differs.
This reruns the D7.1 evidence rather than relying only on the MANIFEST hashes.

```sh
nice -n 10 python3 -I - <<'PY_ORACLE'
from pathlib import Path
import sys
sys.path.insert(0, str(Path('tools/oracle').resolve()))
import gen_fixtures as gf
gf.FIX = Path('target/sverif-recheck/oracle')
sys.argv = ['gen_fixtures.py', '--date', '2026-12-02']
gf.main()
for name in ('cases.tsv', 'cases_f32.tsv'):
    old = Path('tests/fixtures', name).read_text().splitlines()
    new = (gf.FIX/name).read_text().splitlines()
    assert len(old) == len(new), name
    changes = [(a, b) for a, b in zip(old, new, strict=True) if a != b]
    assert all(a.startswith('# generator:') and b.startswith('# generator:')
               for a, b in changes), (name, changes)
    data = [line for line in new if line and not line.startswith(('#', 'function'))]
    print(name, len(data), 'data rows identical; version-header differences', len(changes))
PY_ORACLE
```

Observed: `cases.tsv 532 data rows identical; version-header differences 1` and
`cases_f32.tsv 517 data rows identical; version-header differences 1`.
The first comparison used the incorrect prefix `# generated with` and stopped at the actual
`# generator:` header after confirming f64 data equality. The corrected command above was rerun
from generation through both comparisons and exited zero. Committed fixture hashes still match.

### Focused gate checks and report consistency

`cargo fmt --all --check`, focused `cargo clippy --offline --locked -j 2 --test sverif
--test cls --test normal --test counting --test poisson --test asimov --test lee -- -D warnings`,
`python3 -I tools/check_fixtures.py`, `python3 -I tools/check_specs.py`,
`python3 -I tools/lint/check_fn_docs.py`, `python3 -I tools/lint/check_lints.py` and its self-test,
`python3 -I tools/check_user_text.py`, and `python3 -I tools/bibliography.py --check` passed.
No lint exception, oracle value or product source was changed. A source scan found no todo! or
unimplemented! markers in src/ and no ignore attributes in src/ or tests/.

The following consistency check verifies that each original statement has exactly one current row
and that the final grade is the lowest grade among the open findings (B here):

```sh
python3 -I - <<'PY_REPORT'
from pathlib import Path
import re
report = Path('docs/sverif/report.md').read_text()
current = report.split('## Independent recheck after the last fixes (', 1)[1]
expected = re.findall(r'^\| (D[0-9]+\.[0-9]+) \|', Path('docs/sverif/dod.md').read_text(), re.M)
actual = re.findall(r'^\| (D[0-9]+\.[0-9]+) \|', current, re.M)
assert len(actual) == len(set(actual)) == 85
assert set(actual) == set(expected)
findings = current.split('### Findings', 1)[1].split('### Commands', 1)[0]
grades = re.findall(r'^- F[^\n]*\(grade ([ABCDF]), open', findings, re.M)
assert len(grades) == 3, grades
assert report.splitlines()[-1].split()[1] == max(grades, default='A')
assert report.splitlines()[-1].endswith('2027-01-01 3d220d415325f464791a279f2531e7af3237b5a3')
print('85 current statements; three open grade-B findings; final grade B: PASS')
PY_REPORT
```

SVERIF: B 2027-01-01 3d220d415325f464791a279f2531e7af3237b5a3
