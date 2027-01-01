KEY_TAIL: SVERIF-FIX-R4-1-TOLERANCE-BOUNDS
TITLE: Physstats SVERIF fix R4 1: no test tolerance wider than the row bound
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D7.2). No test is ignored for it. The literal 1e-4 at tests/cls.rs line 101 is wider than the spec bound (k eps of the fixture rows). Use the bound there, then compare the `2` to `64` eps literals of the other tests with their row bounds and tighten each wider one.
Files it may change: tests/*.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/cls.rs, when the f32 and f64 limits are compared, then the tolerance is the row bound and the test passes.
2. Given each tolerance literal in tests/, when compared with the row bound of its function, then none is wider.

KEY_TAIL: SVERIF-FIX-R4-2-UPSTREAM-SCOPE-LIST
TITLE: Physstats SVERIF fix R4 2: list the upstream functions left out of 0.1
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D1.8, scope part). No test is ignored for it. Add to the PLAN.md later list (or an excluded list there) each public method of scipy.stats.poisson, norm and chi2 that Recheck 3 of the report names, and the general profile-likelihood fit.
Files it may change: PLAN.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given dir() of the three scipy distributions, when compared with PLAN.md, then each public method is in scope or listed.
2. Given PLAN.md, when read, then the general profile-likelihood fit is listed with its reason.

KEY_TAIL: SVERIF-FIX-R4-3-PAPER-FORMULAS
TITLE: Physstats SVERIF fix R4 3: finish the formula check against the papers
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D1.8, paper part). No test is ignored for it. State the one-sided convention of the first term of spec/lee.yaml against Gross-Vitells Eq. (3). Compare the CLs, mu_up, Z0 and Z1 formulas with the Cowan et al. paper. Compare Cowan (2012), Read (2002), Li and Ma (1983), Loader (2000) and Garwood (1936) when their files are in docs/sources/; the row needs those files.
Files it may change: spec/lee.yaml, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given spec/lee.yaml, when read, then it states the one-sided convention and what n_ref counts.
2. Given each cited paper in docs/sources/, when its formula is compared, then the report says yes or no with the page.

STATUS (fix open findings):
- SVERIF-FIX-R4-1-TOLERANCE-BOUNDS: partly repaired. tests/cls.rs `float_types_agree` now uses 64 * f32 eps (7.6e-6) in place of 1e-4; `cargo test --test cls` -> 7 passed. The other tolerance literals in tests/ are not compared yet with their row bounds.
- SVERIF-FIX-R4-2-UPSTREAM-SCOPE-LIST: open. It needs a copy of scipy.stats, which is not in this repository (offline run).
- SVERIF-FIX-R4-3-PAPER-FORMULAS: open. It needs the paper files in docs/sources/, which are not there (offline run).
