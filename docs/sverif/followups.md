KEY_TAIL: SVERIF-FIX-R3-1-GO-BIT-EQUALITY
TITLE: Physstats SVERIF fix R3 1: Go bit equality with Rust on fresh points
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D5.15, Go part). No test is ignored for it; `d5_cross_binding_bit_equality` accepts 2 * k * eps * scale for Go and 29 of 410 calls differ. Make Go agree bit for bit (or record an owner decision) and tighten the test. Files it may change: go/, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh TSV, when Go computes every row, then each value equals the Rust value bit for bit.
2. Given the test, when it runs, then it has no wider tolerance for Go.
KEY_TAIL: SVERIF-FIX-R3-2-TOLERANCE-AUDIT
TITLE: Physstats SVERIF fix R3 2: tolerance literals against spec bounds
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (D7.2, D3.13, D3.14, D4.17, D4.18). No test is ignored for it. Compare the literals 1e-4 and 1e-5 of tests/cls.rs, tests/counting.rs, tests/normal.rs and tests/poisson.rs with the spec formula bounds, and finish the partial tests (g(x) and poisson_cdf switches, fc_acceptance tie, gross_vitells and trials_factor, f32 versus f64 rounding). Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each tolerance literal in tests/, when compared with the spec bound, then none is wider.
2. Given D3.13, D3.14, D4.17 and D4.18, when mapped to tests, then each covers the cases named as missing.
KEY_TAIL: SVERIF-FIX-R3-3-UPSTREAM-CITATIONS
TITLE: Physstats SVERIF fix R3 3: upstream paper check (D1.8)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D1.8). No test is ignored for it. Check each formula against the upstream paper once the source files are in docs/sources/; the row needs those files. Files it may change: docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each cited paper, when its formula is compared with the spec, then the result is recorded as yes or no.
