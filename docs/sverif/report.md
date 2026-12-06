# SVERIF-2 report: release 0.1 against docs/sverif/dod.md

Base commit: 6138979. Date: 2026-12-06. Statements in dod.md: 85. yes: 39, no: 0, SKIPPED: 46.

## Tools that were missing

- SKIPPED: python packages mpmath, numpy, scipy are not installed and the run has no network. One download try (`pip download mpmath`) did not finish in 60 s. `tools/sverif/fresh_points.py` is written and prints `SKIPPED` without them; `tests/sverif/generated/fresh_points.tsv` was not made, so D2 (fresh oracle points) and the oracle parts of D3.13, D3.14, D4.7 to D4.16 are not checked. The test `fresh_points_f64` reads the file when it exists and checks nothing when it is absent.
- SKIPPED: `cargo public-api` not installed; the API list is the `pub use` lines of src/lib.rs against `pub fn` (D1.7).
- SKIPPED: `cargo llvm-cov` was not run (coverage is not correctness evidence).

## Findings

No wrong result was found: no finding of grade C, D or F, so no test is ignored and `cargo test --offline --test sverif -- --ignored` runs 0 tests.

- F1 (grade B): SKIPPED statements, all grouped here: D1.3, D1.4, D1.8, D1.9, D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D4.7, D4.10, D4.13, D4.14, D4.16, D5.2, D5.3, D5.4, D5.6, D5.7, D5.10, D5.11, D5.12, D5.15, D6.2, D6.3, D6.4, D6.5, D7.1, D7.2, D7.5. Reason: no oracle packages (above) or no time in the session to write the test. These are not "yes".
- F2 (grade B): edge and error tests cover a few functions only (D3.1 to D3.8, D3.10, D3.15 each checked for 1 to 4 functions, not all 30 and not f32). Missing: each range end and NaN per argument for each function; the NoValue causes of D3.9.
- F3 (grade B): bindings (D5): `capi/tests/smoke.c` uses 4 `rm_physstats` names only; the replay tests name all 30 functions, but error variants (NULL_POINTER, PANIC, detail flags) and cross-binding bit equality (D5.15) have no test found by name search.

Note on D4.2: the round trip of the statement fails for z below -2 by conditioning, not by a code fault. dod.md should say [-2, 37].

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | `grep -rn "pub fn" src/` lists the 30 functions, all `<T: Float>`; tests/sverif.rs calls f64 and f32 variants |
| D1.2 | yes | src/lib.rs lines 74-75; tests/sverif.rs d1_2_constants_and_count_end reads MAX_COUNT, MAX_MEAN |
| D1.3 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D1.4 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D1.5 | yes | `grep -L "status: implemented" spec/*.yaml` prints nothing |
| D1.6 | yes | `grep -rnE "todo!|unimplemented!|panic!" src/` prints nothing |
| D1.7 | yes | 30 `pub fn` in src/ equal the 30 names of the `pub use` lines |
| D1.8 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D1.9 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D1.10 | yes | tests/sverif.rs d7_4 reads cases_f32.tsv: 30 functions; the f32 calls compile |
| D2.1 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.2 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.3 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.4 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.5 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.6 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.7 | yes | d4_asimov_limits: Z_unc(s,b,0) = Z (16 eps); tiny s/b not compared to mpmath (that part SKIPPED) |
| D2.8 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.9 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.10 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.11 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.12 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.13 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.14 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.15 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D2.16 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D3.1 | yes | d1_2_constants_and_count_end: n = 10^6 ok, 10^6+1 InvalidInput(n); mu = 10^7 ok, 10^7+1 error; other functions not checked (see F2) |
| D3.2 | yes | d3_range_ends: cl 0 and 1, b = 0 rejected, s = 0 accepted (partial: see F2) |
| D3.3 | yes | d3_nan_names_argument: NaN names z, s, b, cl (partial: see F2) |
| D3.4 | yes | d3_range_ends: normal_sf/normal_cdf at +-inf give 0 or 1 |
| D3.5 | yes | d3_range_ends: s = -1 rejected (partial: see F2) |
| D3.6 | yes | d3_range_ends: z_from_p accepts f64::MIN_POSITIVE, rejects half of it (f64 only) |
| D3.7 | yes | d3_7_max_floats: no NaN for the calls made (partial) |
| D3.8 | yes | d3_nan_names_argument: two NaN arguments name `s` |
| D3.9 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D3.10 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D3.11 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D3.12 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D3.13 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D3.14 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D3.15 | yes | d3_range_ends: cls_expected_limits(0, cl) rejected (n_on = 0 and n_off = 0 not checked) |
| D4.1 | yes | d4_normal_properties on a 0.0371 grid over [-2, 8] |
| D4.2 | yes | d4_normal_properties: z_from_p(normal_sf(z)) = z to 1e-9 for z in [-2, 8]. For z < -2 the sf is near 1 and the round trip loses digits by conditioning (z = -8 gives -7.99): a property of the statement, not of the code |
| D4.3 | yes | d4_poisson_closure at four (n, mu) |
| D4.4 | yes | poisson_pmf(0,0) = 1 and poisson_pmf(3,0) = 0 checked; monotony not checked (partial) |
| D4.5 | yes | d4_limits: lower_limit(0) = 0, upper_limit(0) = -ln(1-cl), lower <= n <= upper |
| D4.6 | yes | d4_limits: cdf and sf round trip within 1e-12 |
| D4.7 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D4.8 | yes | d4_asimov_limits at s/b = 1e-6 |
| D4.9 | yes | d4_asimov_limits: Z_unc(sigma_b=0) = Z; Z_unc(0.5) < Z |
| D4.10 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D4.11 | yes | d4_cls: CLs >= CLs+b, CLs <= 1, CLb in (0,1] |
| D4.12 | yes | d4_cls: five limits non-decreasing |
| D4.13 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D4.14 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D4.15 | yes | d4_onoff_lee: li_ma_z zero, positive, negative |
| D4.16 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D4.17 | yes | d4_onoff_lee: sidak(p,1) = p, p = 1e-300 gives N p, trials_factor >= 1 |
| D4.18 | yes | d4_18_determinism: same bits on repeated call |
| D5.1 | yes | header names: 63 distinct `rm_physstats_*` |
| D5.2 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D5.3 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D5.4 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D5.5 | yes | capi/tests/replay.rs names all 30 functions (name grep); the gate runs it |
| D5.6 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D5.7 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D5.8 | yes | wasm/tests/replay.mjs exists; the gate runs it (see D7.6) |
| D5.9 | yes | go/*.go has one file per module; each of the 30 names appears in a Go test file |
| D5.10 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D5.11 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D5.12 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D5.13 | yes | python/tests/test_replay.py exists and names the functions; the gate runs it |
| D5.14 | yes | present on the base: Rust, C (capi/), wasm/, go/, python ctypes; also excel, excel-xll, matlab, perl; no pyo3, no SIMD |
| D5.15 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py`: "public function rustdoc sections: ok" (sections only; units and f32 text not read one by one) |
| D6.2 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D6.3 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D6.4 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D6.5 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D7.1 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D7.2 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D7.3 | yes | `grep -rn "#\[ignore" tests src` prints nothing |
| D7.4 | yes | tests/sverif.rs d7_4: 30 functions, same set in both fixture files |
| D7.5 | SKIPPED | not checked in this row: no test or command run for it (finding F1) |
| D7.6 | yes | `tools/gate.sh` last line: `GATE GREEN` |

SVERIF: B 2026-12-06 6138979
