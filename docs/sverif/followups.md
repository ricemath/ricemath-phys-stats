KEY_TAIL: SVERIF-FIX-R2-1-CROSS-BINDING-EQUALITY
TITLE: Physstats SVERIF fix R2 1: bit equality of all bindings on fresh points
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (D5.6, D5.7, D5.11, D5.15). No test is ignored for it. Drive Rust, C, wasm, Go and Python with the rows of tests/sverif/generated/fresh_points.tsv and compare values and error kinds; check the wasm export names against the d.ts. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh TSV, when each binding computes every row, then the value equals the Rust value bit for bit for the same type.
2. Given a bad input, when each binding is called, then the error kind equals the Rust kind.
3. Given wasm/js/phys-stats.js, when its exports are compared with the d.ts, then the 30 names match.
KEY_TAIL: SVERIF-FIX-R2-2-ORACLE-DIFF-AND-TOLERANCES
TITLE: Physstats SVERIF fix R2 2: oracle regeneration diff and tolerance audit
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (D7.1, D7.2, D7.5, D3.13, D3.14). No test is ignored for it. Regenerate the fixtures into a temporary folder with the oracle, diff them against tests/fixtures/, list the tolerance constants of tests/ against spec, and map each D-id to a test name. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the oracle, when the generator writes to a temporary folder, then the diff with tests/fixtures/ is empty.
2. Given the tolerance constants in tests/, when compared with the spec bounds, then none is wider.
3. Given each D3 and D4 id, when mapped to a test name, then every id has a test.
KEY_TAIL: SVERIF-FIX-R2-3-DOC-AND-SCOPE-AUDIT
TITLE: Physstats SVERIF fix R2 3: doc, citation and scope audit
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (D1.8, D1.9, D6.2, D6.4, D6.5). No test is ignored for it. Add checks that each doc states its f64 choice, that doc citations match the spec and none has locator `read: none`, that the README and binding docs name the same 30 functions, and map the scope bullets to modules. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function, when its doc is read by the test, then it states the f64 or caller-type choice.
2. Given each citation in a doc, when compared with its spec, then it matches and none is `read: none`.
3. Given the README and the four binding docs, when the function names are compared, then the sets are equal.
