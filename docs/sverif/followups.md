KEY_TAIL: SVERIF-FIX-1-FRESH-POINTS-AND-ORACLE
TITLE: Physstats SVERIF fix 1: make the fresh oracle points and compare them in tests/sverif.rs
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (SKIPPED statements of D2, D3.13, D3.14, D4.7 to D4.16). No test is ignored for it. On a machine with mpmath, numpy and scipy (venv under target/), run tools/sverif/fresh_points.py, commit tests/sverif/generated/fresh_points.tsv, fix the script if it fails, and extend the replay in tests/sverif.rs to f32 and to the route X column. May change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a Python with mpmath, numpy and scipy, when `python3 tools/sverif/fresh_points.py` runs, then tests/sverif/generated/fresh_points.tsv has the generator line and at least 3 rows for each of the 30 functions, none equal to a fixture row after rounding.
2. Given that file, when `cargo test --offline --test sverif` runs, then fresh_points_f64 checks every row and passes.
3. Given the f32 type, when the fresh rows are replayed, then each value is within the route tolerance of tests/common/mod.rs.

KEY_TAIL: SVERIF-FIX-2-EDGE-TESTS
TITLE: Physstats SVERIF fix 2: edge, error and property tests for all 30 functions
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and F2 (D3.1 to D3.15, D4.4, D4.7 to D4.16 had no or partial tests). Add to tests/sverif.rs one table-driven test per statement: each range end and the value past it, NaN, inf and negative per float argument (name checked), the NoValue causes of D3.9, and the monotony properties. May change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the 30 functions, when called with NaN in each float argument, then the error is InvalidInput naming that argument, in f64 and f32.
2. Given each range_note of spec/*.yaml, when called at the end and just past it, then the end is accepted and the next value gives InvalidInput.
3. Given the five causes of D3.9, when one call is made for each, then each gives NoValue.
4. Given the monotony statements D4.4 to D4.16, when the property run executes, then each holds.

KEY_TAIL: SVERIF-FIX-3-BINDING-TESTS
TITLE: Physstats SVERIF fix 3: error variants and cross-binding checks of the bindings
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D5.2 to D5.4, D5.7, D5.10, D5.15). capi/tests/smoke.c names only 4 rm_physstats functions; add checks of the status codes OK, INVALID_INPUT, NO_VALUE and NULL_POINTER, the detail flags and the output count of array results. May change: capi/tests/replay.rs, capi/tests/smoke.c, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a NULL output pointer, when each array-returning C function is called, then it returns NULL_POINTER and writes nothing.
2. Given NaN in the second argument, when a two-argument C function is called, then the status is INVALID_INPUT and the detail index is 1.
3. Given an input that overflows, when an asimov C function is called in f32, then the status is NO_VALUE.
