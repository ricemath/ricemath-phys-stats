SVERIF definitions of done, written from the inputs only, 2026-12-06, base c06b568

Input limits: this file was written from PLAN.md (scope, design points P1-P16, later list), the 10 spec
files (signature lines, formula, range_note, citations), PROVENANCE.md, the `pub use` lines of src/lib.rs, the
C header, and name lists of wasm, go and python. SKIPPED: no download was tried and no copy of the upstream
sources (scipy 1.18.1, mpmath 1.4.1, numpy 2.5.5, the two papers) was read; upstream names come from
PROVENANCE.md and the spec fields. Function bodies, tests/, capi/tests/, go/*_test.go, python tests and
tools/oracle were not read. No reference value is typed here: SVERIF-2 draws fresh points with the oracle.

Classes: D1 scope, D2 formula, D3 edges, D4 properties (closure, round trips, identities, limits), D5 bindings,
D6 docs, D7 tests. Check names are for SVERIF-2.

| id | statement | input | how SVERIF-2 checks it |
|---|---|---|---|
| D1.1 | All 30 public functions exist with the spec signature, generic over `T: Float` (f32 and f64): asimov_discovery_z, asimov_discovery_z_unc, asimov_exclusion_z, p_value_from_q, p_value_q_tilde, cls_from_q, expected_cls_limit, cls_values, cls_upper_limit, cls_expected_limits, discovery_p_value, lr_discovery_z, discovery_count, fc_acceptance, fc_interval, gross_vitells_p_global, trials_factor, sidak_p_global, upper_limit, lower_limit, central_interval, normal_sf, normal_cdf, z_from_p, li_ma_z, onoff_profile_b, onoff_q, poisson_pmf, poisson_cdf, poisson_sf. | spec/*.yaml `signatures`; src/lib.rs `pub use` lines 78-87 | `grep -n 'pub use' src/lib.rs`, then compile a call of each with f32 and f64 |
| D1.2 | `Error`, `Float`, `MAX_COUNT` (10^6) and `MAX_MEAN` (10^7) are exported at the crate root. | PLAN.md P1-P3; src/lib.rs lines 74-75 | grep `pub use`; compile a use of each; read the constant values |
| D1.3 | `Error` has the variants `InvalidInput { name, reason }` and `NoValue { reason }`, is `#[non_exhaustive]`, and implements `Display` and `core::error::Error`. | PLAN.md P3 | grep `pub enum Error`; compile a `dyn core::error::Error` coercion |
| D1.4 | `Float` is sealed and implemented for f32 and f64 only. | PLAN.md P1 | compile-fail check of a third impl; grep `Sealed` |
| D1.5 | No spec has `status: planned`; each of the 10 spec files has `status: implemented`. | spec/*.yaml `status` | `grep -L 'status: implemented' spec/*.yaml` prints nothing |
| D1.6 | No `todo!`, `unimplemented!` or stub error remains in src/. | PLAN.md status line | `grep -rn 'todo!\\|unimplemented!' src/` prints nothing; grep for stub text in error reasons |
| D1.7 | The set of `pub fn` of the crate equals the 30 functions of the specs (no function without a spec, none in a spec without code). | spec `functions` fields | compare `grep -rn 'pub fn' src/` with the spec lists; `python3 tools/check_specs.py` |
| D1.8 | Each public function of the upstream modules is in scope or in the PLAN.md later list. SKIPPED: no copy of scipy.stats or the papers was read; upstream names come from PROVENANCE.md and the spec citations. In scope: `scipy.stats.poisson` pmf/cdf/sf/ppf, `norm` sf/cdf/isf, `chi2`. In the later list: Gaussian Feldman-Cousins with a boundary, Gross-Vitells for s>1 dof and 2D, `Z_Bi` (needs incomplete beta), Bayesian limits, exclusion Z with background uncertainty. Named in neither: a general profile-likelihood fit (excluded by PLAN.md adjustment 2, not in the later list), the Cowan 2011 `q_mu` p-value for the upper-limit-only case if `p_value_from_q` does not cover it (SVERIF-2 decides). | PLAN.md lines 17-70, PROVENANCE.md | read PLAN.md; list `dir(scipy.stats.poisson)` where scipy is present |
| D1.9 | Every function of the PLAN.md scope list (Gaussian tails, Poisson, limits, Asimov, counting, CLs, FC, asymptotic, on/off, look-elsewhere) maps to at least one public function. | PLAN.md scope list | map the 10 bullets to the 10 modules by name |
| D1.10 | Each function exists for f32 where the spec names both types (all 30). | PLAN.md scope intro | compile each call with `f32`; run the f32 fixtures in tests/fixtures/cases_f32.tsv |
| D2.1 | `normal_sf(z)` equals `scipy.stats.norm.sf(z)` and `normal_cdf(z)` equals `norm.cdf(z)` at fresh points, within the spec tolerance. | spec/normal.yaml `formula`; PLAN P5 | draw 30 new z in [-40, 40] with the oracle (route O) and scipy (route X); compare with the stated k eps |
| D2.2 | `z_from_p(p)` equals `scipy.stats.norm.isf(p)` at fresh p from 1e-300 to 0.999. | spec/normal.yaml; PLAN P5 | fresh oracle points; compare |
| D2.3 | `poisson_pmf`, `poisson_cdf`, `poisson_sf` equal scipy `poisson.pmf/cdf/sf` at fresh (n, mu), including n up to 10^6 and mu up to 10^7. | spec/poisson.yaml `formula` | fresh oracle points; compare within the spec bound |
| D2.4 | `upper_limit`, `lower_limit`, `central_interval` solve P(N<=n;mu)=1-cl and P(N>=n;mu)=1-cl; checked with `scipy.optimize.brentq` on scipy Poisson. | PLAN P8; PROVENANCE.md | fresh (n, cl) points; route X brentq; compare |
| D2.5 | `central_interval` equals the Garwood chi-square form `[chi2.ppf(a/2,2n)/2, chi2.ppf(1-a/2,2n+2)/2]`. | spec/limits.yaml citations (Garwood 1936) | fresh points vs scipy `chi2.ppf` |
| D2.6 | `asimov_discovery_z(s,b)` equals `sqrt(2((s+b)ln(1+s/b)-s))`; `asimov_exclusion_z` equals `sqrt(2(s-b ln(1+s/b)))`; `asimov_discovery_z_unc` equals the Cowan 2011 closed form. | spec/asimov.yaml `formula`; PLAN P9 | fresh points via mpmath at 60 digits |
| D2.7 | `asimov_discovery_z_unc(s,b,0)` equals `asimov_discovery_z(s,b)`, and tiny s/b keeps full digits (no cancellation). | PLAN P9 | fresh points with s/b from 1e-12 to 1e-2 vs mpmath |
| D2.8 | `discovery_p_value(n,b)` returns p = P(N>=n;b) and the matching Z; `lr_discovery_z` equals `sign(n-b) sqrt(2(n ln(n/b) - n + b))`. | spec/counting.yaml; PLAN P10 | fresh points vs scipy `poisson.sf` and mpmath |
| D2.9 | `discovery_count(b,z)` is the smallest n whose discovery Z is at least z. | spec/counting.yaml | fresh (b,z); check Z(n) >= z > Z(n-1) with the oracle |
| D2.10 | `cls_values(n,s,b)` returns [CLs+b, CLb, CLs] with CLs+b = P(N<=n;s+b), CLb = P(N<=n;b), CLs = ratio. | spec/cls.yaml; PLAN P11 | fresh points vs scipy `poisson.cdf` |
| D2.11 | `cls_upper_limit(n,b,cl)` is the s where CLs = 1-cl; `cls_expected_limits(b,cl)` returns 5 limits at the Poisson quantile counts of Phi(-2..2). | spec/cls.yaml; PLAN P11 | fresh points; brentq on scipy CLs; compare |
| D2.12 | `fc_acceptance(mu,b,cl)` is the Feldman-Cousins acceptance interval with the rank R(n)=P(n;mu+b)/P(n;max(n,b)). | spec/fc_poisson.yaml; Feldman and Cousins 1998; PLAN P12 | fresh (mu,b,cl); rebuild the interval in numpy; compare counts exactly except within the stated decision margin |
| D2.13 | `fc_interval(n,b,cl,step,mu_max)` is the union of mu on the grid whose acceptance interval holds n. | spec/fc_poisson.yaml | fresh points; scan the grid with route O; compare within one grid step |
| D2.14 | `p_value_from_q`, `p_value_q_tilde`, `cls_from_q`, `expected_cls_limit` match the Cowan 2011 half-chi-square formulas. | spec/asymptotic.yaml; PLAN P13 | fresh q; scipy `norm`/`chi2`; compare |
| D2.15 | `li_ma_z(n_on,n_off,alpha)` equals the Li and Ma 1983 eq. 17; `onoff_profile_b` solves the profile quadratic; `onoff_q` equals twice the log likelihood ratio. | spec/onoff.yaml; PLAN P14 | fresh points vs mpmath; check the score equation residual of `onoff_profile_b` |
| D2.16 | `gross_vitells_p_global`, `trials_factor`, `sidak_p_global` equal `Q(sqrt q)+n_ref exp(-(q-q_ref)/2)`, its ratio to the local p, and `1-(1-p)^N`. | spec/lee.yaml; PLAN P15 | fresh points vs mpmath |
| D3.1 | Each `range_note` upper end is accepted and the next value past it returns `InvalidInput` (n = 10^6 / 10^6+1; mu, b = 10^7 / above; mu_max/step = 10^6). | spec/*.yaml `range_note`; PLAN P2 | call at the end and just past it, each of the 30 functions with a bounded input |
| D3.2 | Each `range_note` lower end is checked: s, sigma_b, mu, q = 0 accepted; b, tau, alpha, step, sigma = 0 rejected; cl = 0 and cl = 1 rejected. | spec/*.yaml `range_note` | call each function at 0 and at the open ends |
| D3.3 | Each of the 30 functions returns `InvalidInput` for NaN in each float argument, naming that argument. | PLAN P3 | call each function with NaN per argument; check `name` |
| D3.4 | Each function returns `InvalidInput` (or a documented value) for +inf and -inf; `normal_sf`, `normal_cdf` return 0 or 1 for infinite z. | spec/normal.yaml `range_note` | call with +/-inf; compare |
| D3.5 | Negative inputs where the spec says >= 0 or > 0 return `InvalidInput`. | spec/*.yaml `range_note` | call with -1 and -0.0, f32 and f64 |
| D3.6 | Subnormal and smallest-normal inputs: `z_from_p(p)` is accepted at the smallest normal and rejected below it; `poisson_*` results below the smallest normal are 0. | spec/normal.yaml, poisson.yaml `range_note` | call with `f64::MIN_POSITIVE` and half of it; same for f32 |
| D3.7 | The largest finite float (f32::MAX, f64::MAX) is rejected or returns `NoValue` for each float argument, never a panic or NaN. | PLAN P3 | call each function with MAX in each float argument |
| D3.8 | Argument checks run in the order of the arguments: with two bad arguments the first is named. | PLAN P3 | call with two bad arguments; read `name` |
| D3.9 | `NoValue` is reachable from public calls: asimov overflow of s/b, asymptotic denominator below the smallest normal, `discovery_count` past 10^6, `fc_interval` upper end not below mu_max, counting p underflow. | spec/*.yaml `range_note`; PLAN P3 | one call per cause; match `Error::NoValue` |
| D3.10 | `InvalidInput` is reachable from every one of the 30 functions. | PLAN P3 | one call per function |
| D3.11 | f32 overflow: arguments finite in f32 but with a result above f32::MAX (e.g. s/b near 1e38) give `NoValue` in f32 where f64 gives a value. | PLAN P2 and P9 | call asimov functions with f32 and f64 |
| D3.12 | f32 loss: counts up to 10^6 are exact in f32; mu = 10^7 is exact in f32. | PLAN P2 | convert and compare |
| D3.13 | Regime switches: the g(x) series for \|x\| <= 0.5 against the direct form agree across x = 0.5 (both sides); `poisson_cdf` switches the summed side near the mean without a jump; `z_from_p` switches at p = 0.5 without a jump. | PLAN P5, P6, P9 | fresh points on both sides of each switch; compare to route O |
| D3.14 | `fc_acceptance` with b = 0, mu = 0, n = 0 and ties in the rank order (ties to the left) give the documented interval. | PLAN P12 | fresh points; compare with numpy rebuild |
| D3.15 | `cls_expected_limits` rejects b = 0; `onoff_q` and `onoff_profile_b` handle n_on = 0 and n_off = 0. | spec/cls.yaml, onoff.yaml `range_note` | call each |
| D4.1 | `normal_sf` is strictly decreasing, `normal_cdf` increasing, and `normal_sf(z)+normal_cdf(z)` = 1 within 1 ulp; `normal_sf(-z) = normal_cdf(z)`. | spec/normal.yaml; PLAN P5 | property run over 1000 fresh z |
| D4.2 | Round trip: `z_from_p(normal_sf(z))` = z for z in [-8, 37] within the spec bound; `normal_sf(z_from_p(p))` = p. | spec/normal.yaml | property run on fresh points |
| D4.3 | Closure: sum of `poisson_pmf(k,mu)` for k = 0..n equals `poisson_cdf(n,mu)`; `poisson_cdf(n,mu)+poisson_sf(n+1,mu)` = 1; `poisson_sf(0,mu)` = 1. | spec/poisson.yaml; PLAN P6 | property run on fresh (n, mu) |
| D4.4 | `poisson_cdf` is non-increasing in mu and non-decreasing in n; `poisson_pmf(0,mu)` = exp(-mu); `poisson_pmf(n,0)` is 1 for n = 0 and 0 otherwise. | spec/poisson.yaml | property run |
| D4.5 | `upper_limit(n,cl)` is increasing in n and in cl; `lower_limit(0,cl)` = 0; `upper_limit(0,cl)` = -ln(1-cl); `lower_limit(n,cl) <= n <= upper_limit(n,cl)`. | spec/limits.yaml; PLAN P8 | property run; the n = 0 value vs mpmath |
| D4.6 | Round trip: `poisson_cdf(n, upper_limit(n,cl))` = 1-cl and `poisson_sf(n, lower_limit(n,cl))` = 1-cl within the root tolerance (one ulp bracket). | PLAN P7, P8 | property run |
| D4.7 | `central_interval(n,cl)` has lower <= upper and equals the two one-sided limits at level (1+cl)/2. | spec/limits.yaml | property run |
| D4.8 | Asimov Z is increasing in s, decreasing in b at fixed s, 0 at s = 0, and for s << b tends to s/sqrt(b) (relative error O(s/b)). | spec/asimov.yaml; Cowan 2011 | property run; limit at s/b = 1e-6 |
| D4.9 | `asimov_discovery_z_unc` decreases in sigma_b and tends to `asimov_discovery_z` as sigma_b -> 0. | spec/asimov.yaml | property run |
| D4.10 | `discovery_p_value` p is non-increasing in n; the Z matches `z_from_p(p)`; `discovery_count` is non-decreasing in z and in b. | spec/counting.yaml | property run |
| D4.11 | `cls_values`: CLs >= CLs+b, CLs <= 1, CLb in (0,1]; CLs+b is decreasing in s; with b = 0, CLs = CLs+b / 1. | spec/cls.yaml | property run |
| D4.12 | `cls_expected_limits` returns 5 values non-decreasing from -2 to +2 sigma, the median between. | spec/cls.yaml; PLAN P11 | property run |
| D4.13 | `fc_acceptance` intervals are nested (n_lo and n_hi non-decreasing in mu) and contain at least cl probability; `fc_interval` lower <= upper, and widens with cl. | spec/fc_poisson.yaml; Feldman and Cousins 1998 | property run; coverage sum with `poisson_cdf` |
| D4.14 | `p_value_from_q`: p = Q(sqrt q) and the two-sided pair is monotone in q; `cls_from_q` in [0,1] and decreasing in q; `expected_cls_limit` increasing in n_sigma. | spec/asymptotic.yaml | property run |
| D4.15 | `li_ma_z` is 0 when n_on = alpha n_off, positive above, negative below, and non-decreasing in n_on; `onoff_q(s)` >= 0 and 0 at the best-fit s. | spec/onoff.yaml; Li and Ma 1983 | property run |
| D4.16 | `onoff_profile_b` is positive, and for tau -> infinity tends to the known-background limit. | spec/onoff.yaml | property run on fresh points |
| D4.17 | `gross_vitells_p_global >= p_local` Q(sqrt q); `trials_factor >= 1`; `sidak_p_global(p,1)` = p and `sidak_p_global` is increasing in trials, below 1; small p gives about N p without loss. | spec/lee.yaml; Gross and Vitells 2010 | property run; p = 1e-300 |
| D4.18 | Determinism: the same inputs give the same bits on repeated calls and in the f64-versus-f32 route as described in the spec (f32 equals f64 rounded once for published-coefficient formulas). | PLAN intro; owner decision D45 | repeat calls; compare bits |
| D5.1 | C (`capi/include/ricemath_physstats.h`): 63 `rm_physstats_*` names are exported: 30 functions in f64, 30 in f32 and 3 helpers. | header; spec `functions` | `grep -o 'rm_physstats_[a-z_0-9]*' header \| sort -u`; compare with the 30 x 2 list; name the 3 extras |
| D5.2 | C status codes: OK 0, INVALID_INPUT 1, NO_VALUE 2, NULL_POINTER 3, PANIC 4, UNKNOWN_ERROR 5; INVALID_INPUT and NO_VALUE map the two `Error` variants. | header lines 17-22 | grep defines; call with a bad input and a NoValue input |
| D5.3 | C error detail flags (EXPECTED 1, FOUND 2, INDEX 4, EXPECTED_VALUE 8) are set for the argument named in the Rust error. | header lines 23-26 | call with NaN in the second argument; read the index |
| D5.4 | C: a null output pointer returns NULL_POINTER and does not write; array-returning functions write the documented count (2, 3 or 5 values). | header | call with NULL; read the output |
| D5.5 | C library replays cases.tsv and cases_f32.tsv within the route tolerance. | tests/fixtures/MANIFEST | build capi, replay the rows with a small driver; compare k eps scale |
| D5.6 | wasm (`wasm/src/lib.rs`, `wasm/js/phys-stats.js`, `phys-stats.d.ts`): every one of the 30 functions is exported in f64 and f32 forms, and the d.ts names match the js. | wasm/js/phys-stats.d.ts | `grep -n '^export' wasm/js/phys-stats.js` vs the 30 names |
| D5.7 | wasm maps `InvalidInput` and `NoValue` to distinct JS errors that carry the argument name or reason. | wasm/js/phys-stats.js | call from node with NaN and an overflow input |
| D5.8 | wasm replays the fixtures within the route tolerances (run by node, no network). | tests/fixtures/MANIFEST | node script over the tsv rows |
| D5.9 | Go pure (`go/*.go`, module in go.mod): each of the 30 functions has an exported Go name; modules asimov, asymptotic, cls, counting, fc_poisson, lee, limits, normal, onoff, poisson each hold their functions. | `grep -n '^func [A-Z]' go/*.go` | count names; compare with the 30 |
| D5.10 | Go errors: `ErrInvalidInput` and `ErrNoValue` are matched by `errors.Is` through `*InvalidInputError{Name,Reason}` and `*NoValueError{Reason}`. | go/errors.go lines 5-25 | grep; read |
| D5.11 | Go supports f32 and f64 through a generic float constraint and replays the fixtures within tolerance. | go/float.go | `go test ./...` is SVERIF-2's task; here read the constraint |
| D5.12 | Python ctypes (`python/ricemath_phys_stats/`): `__init__.pyi` lists the 30 functions; `_errors.py` has `PhysStatsError`, `InvalidInputError` (a `ValueError`), `NoValueError`, `NullPointerError`, `PanicError`, `UnknownError`, one per C status. | __init__.pyi; _errors.py | `grep -c '^def ' __init__.pyi`; grep classes |
| D5.13 | Python replays the fixtures within tolerance and f32 inputs round as in the C f32 entry points. | tests/fixtures/MANIFEST | run the python replay with the built C library |
| D5.14 | Binding surfaces absent from the base (pyo3, SIMD) are not a finding; SVERIF-2 lists which surfaces were present. | task text, owner 2026-12-06 | `ls` the repository root and read PLAN.md |
| D5.15 | All present bindings give the same value (bit-equal for the same T) as the Rust crate on 100 fresh points per function, and the same error kind on bad input. | PLAN P4 | drive Rust, C, wasm, Go and Python with one fresh TSV |
| D6.1 | Every public item (30 functions, `Error`, `Float`, 2 constants) has a doc comment with units (or `none`), valid range, citation and the f32 rule. | PLAN P2; owner decision D45 | `cargo doc`; read the docs; tests/fn_docs.rs is a check, not the source |
| D6.2 | Each function doc states whether it computes in f64 and rounds once (published f64 coefficients) or uses the caller's number type. | owner decision D45 | read each doc comment; list the choice per function |
| D6.3 | Each public function has at least one doc example that compiles and runs. | task D6 | `cargo test --doc` counts one per function |
| D6.4 | Each citation in a doc matches a citation in its spec; no locator appears that the spec marks `read: none`. | PLAN Sources; AGENTS.md citation rule | compare doc and spec citations |
| D6.5 | The README, docs/c-api.md, wasm.md, go.md and python.md name the same function set and error model as the Rust docs. | docs/*.md | grep function names in each file |
| D7.1 | Every fixture row comes from tools/oracle (60-digit oracle, route X scipy) and never from the crate; each row has a generator record in MANIFEST. | PLAN P16; tests/fixtures/MANIFEST | regenerate the tsv with `tools/oracle/gen_fixtures.py` into a temporary folder and diff |
| D7.2 | No test tolerance is wider than the row bound k eps scale of the fixture or the spec tolerance. | PLAN P4; spec `formula` | grep tolerance constants in tests/; compare with the spec |
| D7.3 | No test carries `#[ignore]` without a reason string; no test is commented out. | task D7 | `grep -rn '#\[ignore' tests src` |
| D7.4 | Every one of the 30 functions has fixture rows in both cases.tsv and cases_f32.tsv. | spec `fixture` fields | count distinct function names in column 1 |
| D7.5 | Edge tests (D3) and property tests (D4) exist for each module; SVERIF-2 records any D-statement with no test. | this file | map each D-id to a test name; list gaps |
| D7.6 | The gate is green: `tools/gate.sh` ends with `GATE GREEN` on the base. | AGENTS.md | run the gate with run-local temporary and cache folders |

Total statements: 85.
