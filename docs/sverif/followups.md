# Retained verification findings

This records repairs and limits for PHYSSTAT-SVERIF-FIX-OPEN-FINDINGS. It does not assign a grade.
The chronological report remains intact. Its final Recheck 3 says that only F1/D1.8 and F1/D7.2
remain open; F2, F3 and the other D-statements were closed in earlier fixes. Historical SKIPPED/no
entries are not fresh failures when the later report gives a specific passing check.

| Finding | Disposition and proof |
|---|---|
| R4-1 / D7.2, CLs comparison | repaired: `tests/cls.rs::float_types_agree` reads the actual generated row via `tests/support/sverif_bounds.rs::assert_row`. The case's k is 16, rather than the old test's 64 or the function maximum 32. Both calls use the f32-rounded confidence level. `float_types_reject_excess_error` rejects an injected 32-eps error that the old 64-eps assertion accepted. |
| R4-1 / D7.2, other direct-value literals | repaired for the reported release 0.1 sites: `tests/normal.rs::round_trip_and_reflection`, `tests/counting.rs::f32_agrees_with_f64`, `lr_near_equality_keeps_digits`, `tests/poisson.rs::large_counts_in_f32` and `tests/asimov.rs::tiny_signal_keeps_digits` use their actual row's k, scale and oracle. No reference value was typed or regenerated. `tests/sverif.rs::d7_2_literals_not_wider_than_spec_bound` repeats the four reported comparisons against actual rows, without the obsolete literal listing or function-maximum bound. |
| R4-1 / D7.2, remaining epsilon/approximation checks | repaired in the audited sites as described in report.md's retained-finding audit. The 2/4/8/16-eps checks are below the minimum k=16 where they compare a value; composite identities and asymptotic approximations need an algebraic error budget rather than a row for a different input. The 64-eps central-interval identity now uses 16 eps; the trials-factor identity uses 16 eps. Asimov and Sidak approximation tests now state their remainder limits. This is not an audit of every later expansion module or binding. |
| R4-2 / D1.8, upstream scope | repaired as an explicit exclusion inventory in `docs/sverif/upstream-scope.md`. Local scipy 1.16.3 introspection lists every public callable method of poisson, norm and chi2; the inventory classifies all of them. PLAN.md already excludes a general profile fit in adjustment 2. PLAN.md is outside this packet's allowed paths and the owner forbids changing the plan, so the requested additional list is recorded in docs instead. The installed version cannot prove completeness for a different scipy version. |
| R4-3 / D1.8, look-elsewhere convention | repaired: `spec/lee.yaml` states the one-sided local Q(sqrt(q)) convention, the meaning of n_ref as expected upward crossings of that same statistic, and that the bound is not clipped. `tests/sverif.rs::d1_8_one_sided_lee_convention` failed before this change and passes afterward. The numerical formula and its generated references did not change. |
| R4-3 / D1.8, source-paper comparisons | cannot be closed from the files supplied in this offline checkout: none of the cited statistical papers is present under docs/sources/. In particular there is no source text for checking the remaining Cowan CLs, mu_up, Z0/Z1 formulas or the conventions in Gross-Vitells. The historical claim that three papers are present does not describe this checkout. Read (2002), Li and Ma (1983), Loader (2000), Garwood (1936), Cowan (2012), and the Feldman-Cousins comparison also cannot be rechecked here. No new page, equation locator or claim of having read a paper is added. This source comparison remains unverified. |
| Historical D1.7 public-api command and coverage skip | reason: public-api tooling is not required for the repository's spec/export checks; `tools/check_specs.py` checks the present API and the existing SVERIF surface/doc tests pass. No coverage percentage proves a numerical result. This task does not claim to have run those optional tools. |
| Historical D7.1 oracle regeneration | repaired by the prior regeneration recorded in Recheck 2; this task runs `tools/check_fixtures.py` to verify the committed files and generator hashes. It does not claim another full oracle regeneration. Fresh f64/f32 replay tests run against the committed independently generated TSV. |
| Historical ignored tests and other SKIPPED statements | the focused SVERIF run passes with zero ignored tests. The latest recheck closes the other D-statements; its named edge, property, documentation and cross-binding tests are rerun here. There is no retained passing ignored test to enable. |
| D7.6 full gate | execution belongs to the factory under this session's explicit rule. This run executes the affected Rust suites, format, clippy, spec, fixture and lint checks only; it does not claim GATE GREEN. |

Red/green proof: before the repairs, the injected-error CLs regression failed because the old
comparison did not panic; the convention test failed because the spec had no convention field.
After the repairs both pass. The row-bound helper also rejects NaN and a nonzero result for a
zero-scale row; these checks avoid false passes at the two important tolerance boundaries.

Validation on the repaired files:

- `nice -n 10 cargo test --offline --locked -j 2 --test cls --test normal --test counting --test poisson --test asimov --test lee --test asymptotic --test limits --test onoff --test fc_poisson --test sverif`: 109 tests pass, including both fresh-point replays and the C/Python/wasm/Go comparison.
- `nice -n 10 cargo test --offline --locked -j 2 --no-default-features --test cls --test normal --test counting --test poisson --test asimov --test lee --test sverif -- --skip d5_cross_binding_bit_equality`: 82 tests pass; the cross-binding comparison is covered in the default-feature run.
- Focused `cargo clippy --offline --locked -j 2` for cls, normal, counting, poisson, asimov, lee and sverif with `-D warnings`: passes.
- `cargo fmt --all --check`, `python3 -I tools/lint/check_lints.py`, `python3 -I tools/check_specs.py`, `python3 -I tools/check_fixtures.py` and the base-relative `git diff --check`: pass. No lint exception was added and the fixture hashes are unchanged.
- The runtime inventory comparison against the scope table reports all 23 poisson, 25 norm and 25 chi2 public callable methods classified, without overlap or omissions.

`mw-test` was attempted with both the test path and the focused Cargo command; its wrapper appended
unrelated Python test paths to Cargo and failed before compilation. The equivalent focused Cargo
commands above were used directly. No whole-gate command was run.
