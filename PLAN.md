# PLAN: ricemath-phys-stats

Status 2026-12-02: all rows of release 0.1 are done; release 0.1.0 is ready for the owner.
Nothing is published; the owner performs the first publish using `docs/release-checklist-0.1.md`.
Plan source: the owner's `ricemathplan` directory (domains/stat-statistics-mc.md row STAT-4;
08-owner-decisions.md; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate (the note of STAT-4: "HEP-heavy; complements pyhf; strong demand")

pyhf is a Python package for binned likelihood fits; this crate does not fit models and does not overlap
it. It gives the small closed statistics of counting experiments that every analysis needs and that have
no `no_std` Rust home: it runs on microcontrollers and in WebAssembly, works in `f32` and `f64`, gives the
same bits on every platform (libm), and uses stable forms where the textbook forms lose all digits (tiny
signals, large counts, tiny p-values). Each function has generated fixtures from a 60-digit oracle, an
independent second route and a provenance record: the reason to choose it over a hand-written formula.

## Scope of release 0.1

Counting experiments with one Poisson count (or one on/off pair), for `f32` and `f64`:

- Gaussian tails and significances (seed): `Q(z)`, `Phi(z)`, `Z` from a p-value.
- Poisson probabilities (seed): `P(N = n)`, `P(N <= n)`, `P(N >= n)` in stable forms.
- Classical limits (seed): upper and lower limits and the central (Garwood) interval of a Poisson mean.
- Asimov significances: discovery (with and without a background uncertainty) and exclusion.
- Observed significance: the p-value and `Z` of a count over a known background, the likelihood-ratio
  `Z`, the count needed for a discovery.
- `CLs`: `CLs+b`, `CLb`, `CLs`, the `CLs` upper limit, the expected limits with their bands.
- Feldman-Cousins for a Poisson count with known background: the acceptance interval and the confidence
  interval on a grid.
- Asymptotic profile likelihood: p-values of `q0`, `q_mu`, `q~_mu`; the asymptotic `CLs`; the expected
  limit bands.
- On/off: the significance of Li and Ma, the profiled background, the profile likelihood ratio `q(s)`.
- Look-elsewhere: the global p-value of Gross and Vitells (one degree of freedom), the trials factor, Sidak.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until
the owner publishes; no dependency on another ricemath crate (the root search is a private solver,
`src/solve.rs`); dependency `libm` only, no dev-dependency; lint standard v1 (`tools/lint/`, section 4 of
`AGENTS.md`).

Adjustments to the plan row STAT-4 (2026-12-01, the seed's recommendation; the owner may change them):

1. "Poisson with background" is the counting module (p-value, `Z`, discovery count) and the background
   argument of `CLs` and Feldman-Cousins. The classical limits without background are in the seed: they
   prove the solver chain.
2. "Profile likelihood helpers" are the asymptotic formulas (Wilks and Wald laws, the Asimov data) and the
   on/off model, whose profile is closed-form. A general profile-likelihood fit (many nuisance parameters,
   a minimizer) is not in 0.1: that is the field of pyhf.
3. Feldman-Cousins is the Poisson case with known background on a caller grid of `mu` (step and end are
   inputs). The Gaussian case with a physical boundary and the background uncertainty are later rows.
4. Look-elsewhere is the one-dimensional up-crossing bound with one degree of freedom (half chi-square) and
   Sidak. The bound for `s` degrees of freedom and the two-dimensional Euler-characteristic form are later.
5. No binned likelihoods, no histograms, no data tables: the caller gives every count and mean.

Later, not in 0.1: Feldman-Cousins for a Gaussian with a boundary and with a background uncertainty
(Cousins-Highland or profile); the Gross-Vitells bound for `s` degrees of freedom and in two dimensions;
the exclusion significance with a background uncertainty; Bayesian limits with other priors; the binomial
`Z_Bi` of the on/off problem (the incomplete beta function now exists as `beta_cdf`); compensated sums; the Python package
(its own repository), a C ABI and other languages, the platform matrix of the owner decision of
2026-11-28.

## Design points

| # | Point |
|---|---|
| P1 | A sealed trait `Float` (`src/float.rs`), for `f32` and `f64` only, with the constants, `From<u16>`, `from_u32` (counts), `from_f64` (rounds to the type), `to_f64`, and the operations of `libm` (`erfc` and `ln_gamma` among them). |
| P2 | Units: none. Counts are `u32` up to `MAX_COUNT = 10^6` (exact in `f32`); means are expected counts up to `MAX_MEAN = 10^7`; a confidence level is in `(0, 1)`; a p-value and a significance are one-sided, `p = 1 - Phi(Z)`. |
| P3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` and `NoValue { reason }`. Inputs are checked first, in the order of the arguments, with the helpers of `src/error.rs` (`check_finite`, `check_nonneg`, `check_positive`, `check_mean`, `check_count`, `check_level`, `invalid`, `no_value`). `NoValue`: a p-value or denominator below the smallest normal value, an overflow, a search that passes its end. |
| P4 | Accuracy. Each fixture row holds its bound `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`), `scale = |o|`. `k` is the smallest power of two at least 4 times the largest error of a float model of the stated operations (numpy scalars, one rounding per operation, the operation order of the stub doc), and at least 16. A row with `o = 0` is exact, or absolute (scale 1) where the stated method gives a small value. Counts are exact; a decision of Feldman-Cousins closer than a margin (`1e-9` in f64, `1e-4` in f32) has a bound of one count or one grid step. |
| P5 | `normal`: `Q(z) = erfc(z / sqrt 2) / 2` (no cancellation in either tail); `z_from_p` by Newton steps on `ln Q` from the upper bound `sqrt(-2 ln p)` (monotone, `ln Q` is concave); `p > 0.5` by the exact reflection `1 - p`. |
| P6 | `poisson`: the saddle-point form `exp(-(stirlerr(n) + bd0(n, mu))) / sqrt(2 pi n)`; sums from the largest term into the tail; the other side as `1 - tail`. |
| P7 | `solve::root_decreasing`: doubling of the upper end, then bisection until no value of the type lies between the ends; the result is the smallest probe with `f <= 0`. |
| P8 | `limits`: roots of `P(N <= n; mu) = 1 - cl` and `P(N >= n; mu) = 1 - cl`. |
| P9 | `asimov`: `Z0 = sqrt(2 b h(s / b))`, `Z1 = sqrt(-2 b g(s / b))`, with the series of `g(x) = ln(1 + x) - x` for `|x| <= 0.5`; the background-uncertainty form with the first-order terms cancelled exactly. |
| P10 | `counting`: `p = P(N >= n; b)`, `Z = z_from_p(p)`; the signed likelihood-ratio `Z` by `h`; the discovery count by doubling and bisection over counts. |
| P11 | `cls`: `CLs = CLs+b / CLb`; the limit by `root_decreasing`; the expected limits at the Poisson quantile counts of `Phi(-2) ... Phi(2)`. |
| P12 | `fc_poisson`: the rank `R(n) = P(n; mu + b) / P(n; max(n, b))`, growth from the maximum (ties to the left), the grid scan of `mu`. |
| P13 | `asymptotic`: the half-chi-square law, the `q~` boundary, the asymptotic `CLs` and the band formula. |
| P14 | `onoff`: Li-Ma as a sum of two nonnegative terms `e h(n / e - 1)` with `n / e - 1` from one difference; the profiled background by the stable root of the quadratic. |
| P15 | `lee`: `Q(sqrt q) + n_ref exp(-(q - q_ref) / 2)`, the trials factor, Sidak by `-expm1(N ln_1p(-p))`. |
| P16 | Fixtures: `tests/fixtures/cases.tsv` (f64) and `cases_f32.tsv` (f32), columns `function case args index error o scale k x`; `args` holds counts as whole numbers and floats rounded to the type. Every function name is unique in the crate, so the report row can re-export all of them at the root. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. The formulas are the Poisson
and normal distributions and the likelihood ratio, written from the mathematics. The specs cite the papers
that the plan row names (Feldman and Cousins 1998; Cowan, Cranmer, Gross and Vitells 2011) and others
(Read 2002, Li and Ma 1983, Gross and Vitells 2010, Loader 2000, Garwood 1936), all with `read: none` and
no locator. No code of a statistics package was read or copied (`PROVENANCE.md`). mpmath, numpy and scipy
were called for values only.

| Route | What | Where |
|---|---|---|
| O | The stated operations in mpmath at 60 digits (exact `ln n!` in place of the Stirling series; 30 digits for the decisions of Feldman-Cousins), from the inputs rounded to the type | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: the incomplete gamma functions for the normal tail, the Poisson sums and the limits; Illinois iteration in place of bisection; the Bayesian flat-prior integral for the `CLs` limit; quadrature of the density of `q~`; the full sort of `R` for Feldman-Cousins; the on/off likelihood maximized at the Asimov data; textbook log forms; `1 - (1 - p)^N` at 120 digits. The generator stops when O and S differ by more than `1e-25` relative (largest seen: about `1e-30`) | the generator only |
| X | `scipy.stats` (norm, poisson, chi2), `scipy.optimize.brentq` and numpy float64 of the textbook forms (a coarse check: `x` dropped when farther than `1e-6` relative from `o`) | the `x` column |
| P | Properties in the test files: sums close to 1, recurrences, symmetry, monotonicity, round trips, closed forms at `n = 0`, Li-Ma equal to the root of `q(0)` | the test files |

Hard cases in the fixtures: `n = mu = 10^6` (the textbook Poisson form keeps no digit in f32;
`tests/replay_guard.rs` shows it fails), `s / b = 1e-12` (the textbook Asimov form loses all digits), a
background uncertainty whose square underflows (`1e-200`), `p = 1e-300` and the smallest normal value for
`z_from_p`, Sidak with `p = 1e-12`, a Li-Ma significance near 0 (`alpha` one part in `10^7` from the
balance: its bound is about `2^22 eps` relative, the rounding of `alpha n_off`), a profiled background with
`s = 10^8`, `CLs` limits at `n = 0` for several backgrounds, Feldman-Cousins intervals whose acceptance
decisions are close to a tie in f32 (the one-step bound). Results below the smallest normal value of `f32` are left out of the f32 file (the header counts
them).

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tools/` or `tests/common/`. The tolerances are
set from the float model of the stated operation order, not from the code of the row. If a row cannot meet
a tolerance with the method of its stub doc, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (case, index), the largest measured error in units of the
fixture bound, and the operation order used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `normal`, `poisson`, `limits`, `solve`, oracle, fixtures, stubs, specs, gate, lint standard v1 | - |
| ASIMOV-SIGNIFICANCE | `asimov`: 3 functions | - |
| COUNTING-SIGNIFICANCE | `counting`: 3 functions | - |
| CLS-METHOD | `cls`: 3 functions | - |
| FELDMAN-COUSINS-POISSON | `fc_poisson`: 2 functions | - |
| ASYMPTOTIC-PROFILE-LIKELIHOOD | `asymptotic`: 4 functions | - |
| ON-OFF-PROFILE-LIKELIHOOD | `onoff`: 3 functions | - |
| LOOK-ELSEWHERE | `lee`: 3 functions | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all seven rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | `capi/`: C library for 30 numerical functions in f64/f32 (60 entry points), three utilities, tests and `docs/c-api.md` with a gate-checked example | release 0.1 core |
| PYTHON-1 to -4 | `python/`: unpublished ctypes package, all f64/f32 calls, equal-bit fixture replay, thread checks and `docs/python.md` with a checked example | C library rows |
| WASM-1 to -4 | `wasm/`: WebAssembly module, private JavaScript wrapper, types check, native-bit fixture replay and `docs/wasm.md` with a gate-checked Node example | C library rows |
| EXACT-NUMBERS-RS | `tools/check_exact_numbers.py` and `tools/exact_scope.txt`: the gate stops on a rounded decimal literal in the new Rust source files (`docs/expansion/exact-numbers-rs.md`). |

Each function row edits only its own module file and spec file and creates its own test file (disjoint
files), so the seven function rows run in parallel without conflicts. A row may call the seed modules
(`normal`, `poisson`, `limits`, `solve`, the helpers of `error`); no function row calls the module of
another function row (the rows that need `g` and `h` write their own private copy from the doc of
`src/asimov.rs`).

## Not measured or not done in the seed

- The bounds of the row functions come from a float model of the stated operation order (numpy with
  `math.erfc` and `math.lgamma` rounded to the type in place of libm); a different order or a libm that
  differs by more than an ulp may need the factor 4 of `k`.
- The Li-Ma rows near the balance and `onoff_q` at a signal near `s_hat` have large `k` by design (the
  rounding of `alpha n_off` and of the profiled background): the rows report them as they are.
- No comparison with pyhf, ROOT, published Feldman-Cousins tables or another package.
- Speed is not measured. The Feldman-Cousins grid scan costs one acceptance interval per grid point.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
