# ricemath-phys-stats

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-06 18:28:18 UTC
Development branch: `dev-002`
Commits main..dev-002: 24
Commits to the 500 close: 476

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 73 | 0 | 0 | 2 |

Last 10 merged tasks:
- None recorded.

In work now:
- `PHYSSTAT-MATLAB-3-DOCUMENT-OCTAVE-PACKAGE-AND-README`
- `PHYSSTAT-XLL-3-XLL-DOCUMENT-UNBLOCK-AND-README`

Last cycle close: dev-001 → dev-002 at 2026-12-05 01:55:37 UTC
<!-- factory-progress:end -->

Rust statistics for engineers and scientists analysing Poisson counting experiments: unit-free probabilities, Gaussian and Asimov significances, CLs limits, Feldman-Cousins intervals, and Li-Ma on/off significance.

A pure Go port of every function is in `go/` (package `physstats`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## What you can compute

- [Convert Gaussian p-values and one-sided significances](docs/guide/gaussian-p-values-and-significances.md).
- [Compute Poisson probabilities and Garwood confidence limits](docs/guide/poisson-probabilities-and-confidence-limits.md).
- [Compute Asimov discovery and exclusion significance](docs/guide/asimov-discovery-and-exclusion-significance.md), including discovery with background uncertainty.
- [Test an observed count against a known background](docs/guide/observed-count-significance.md), or find the count needed for discovery.
- [Compute CLs signal limits and expected bands](docs/guide/cls-signal-limits-and-expected-bands.md).
- [Compute Feldman-Cousins Poisson intervals](docs/guide/feldman-cousins-poisson-intervals.md) with known background on a caller grid.
- [Convert asymptotic profile-likelihood statistics to p-values](docs/guide/asymptotic-profile-likelihood-p-values.md), CLs and expected limits.
- [Compute Li-Ma significance and on/off profile likelihood](docs/guide/li-ma-on-off-profile-likelihood.md).
- [Correct for the look-elsewhere effect](docs/guide/look-elsewhere-global-p-values.md) with Gross-Vitells or Sidak.

Use the [guide index and question map](docs/guide/index.md) to choose a function.

## Install and compute a discovery significance

Release 0.1.0 is ready for the owner; nothing is on crates.io yet.
`Cargo.toml` keeps `publish = false`; the [release checklist](docs/release-checklist-0.1.md)
records the remaining owner steps. In a local consumer's
`[dependencies]`, use the checkout path (adjust it to your directory):

```toml
ricemath-phys-stats = { path = "../ricemath-phys-stats-rust" }
```

For an observed count over a known background, compute the exact Poisson p-value and its
one-sided Gaussian significance. This block is the body of a function returning `Result<(), Error>`;
[tests/doc_examples.rs](tests/doc_examples.rs) runs it as `readme_block_1`.

```rust
use ricemath_phys_stats::{Error, discovery_p_value, normal_sf, upper_limit};

let [p, z] = discovery_p_value(10, 3.2_f64)?;
assert!(p > 0.0 && p < 1.0);
assert!(z > 0.0);
let recovered = normal_sf(z)?;
assert!((recovered - p).abs() <= 32.0 * f64::EPSILON * p);
let limit = upper_limit(0, 0.9_f64)?;
assert!(limit > 0.0);
Ok::<(), Error>(())
```

The observed count is 10 events and the background mean is 3.2 expected events.
The final calculation is a classical upper limit for zero observed events at confidence level 0.9,
with no background subtraction. See the corresponding [rustdoc](src/counting.rs) and [limits](src/limits.rs).

For an Asimov example, `ricemath_phys_stats::asimov_discovery_z(10.0_f64, 100.0)?`
computes the median discovery significance for 10 expected signal events over 100 expected
background events (about 0.984 standard deviations). The background is treated as known.

## Find a function

Every function below is re-exported at the crate root. All return `Result<value, Error>`.
Counts and expected counts are dimensionless event numbers. Probabilities, confidence levels,
likelihood-ratio statistics and exposure ratios are dimensionless. `Z` is a one-sided Gaussian
significance in standard deviations (often called sigma), with `p = 1 - Phi(Z)`.

Summaries and short ranges follow [spec/](spec/). The two error columns copy `worst` from
[the validation report](docs/validation-report.json): maximum route O error in units of
`eps * scale` across the fixture outputs, with `eps` for the stated float type.
These are measured errors, not fixture bounds; see the validation section below.

| Function | What it gives | Stated range (short form) | Largest O error f64 | Largest O error f32 |
|---|---|---|---:|---:|
| `normal_sf` | `Q(z)` (probability) | z not NaN; infinities allowed | 2.430e+02 | 8.691e+00 |
| `normal_cdf` | `Phi(z)` (probability) | z not NaN; infinities allowed | 2.430e+02 | 6.429e-01 |
| `z_from_p` | `Z` (standard deviations) | finite p: smallest normal <= p < 1 | 6.954e+02 | 4.241e+02 |
| `poisson_pmf` | `P(N = n)` (probability) | n <= 1e6; finite mu in [0, 1e7]; underflow gives 0 | 9.156e+01 | 3.627e+01 |
| `poisson_cdf` | `P(N <= n)` (probability) | n <= 1e6; finite mu in [0, 1e7]; underflow gives 0 | 1.135e+02 | 1.929e+02 |
| `poisson_sf` | `P(N >= n)` (probability) | n <= 1e6; finite mu in [0, 1e7]; underflow gives 0 | 2.790e+02 | 2.429e+02 |
| `upper_limit` | Upper mean (expected events) | n <= 1e6; finite cl in (0, 1) | 1.897e+00 | 1.160e+00 |
| `lower_limit` | Lower mean (expected events) | n <= 1e6; finite cl in (0, 1) | 1.218e+00 | 3.012e+00 |
| `central_interval` | `[mu_lo, mu_up]` (expected events) | n <= 1e6; finite cl in (0, 1) | 1.548e+00 | 1.529e+00 |
| `asimov_discovery_z` | Median discovery `Z` (standard deviations) | finite s >= 0, b > 0; overflow: NoValue | 1.814e+00 | 1.303e+00 |
| `asimov_discovery_z_unc` | Median discovery `Z` (standard deviations) | finite s, sigma_b >= 0, b > 0; overflow: NoValue | 1.799e+00 | 3.197e+00 |
| `asimov_exclusion_z` | Median exclusion `Z` (standard deviations) | finite s >= 0, b > 0; overflow: NoValue | 1.150e+00 | 1.037e+00 |
| `discovery_p_value` | `[p, Z]` (probability, standard deviations) | 1 <= n <= 1e6; finite b in (0, 1e7]; unusable p: NoValue | 2.850e+02 | 1.361e+02 |
| `lr_discovery_z` | Signed `Z` (standard deviations) | n <= 1e6; finite b in (0, 1e7] | 9.997e-01 | 9.736e-01 |
| `discovery_count` | Smallest `n` (`u32`, events) | finite b in (0, 1e7], z > 0; count above 1e6: NoValue | 0.000e+00 | 0.000e+00 |
| `cls_values` | `[CLs+b, CLb, CLs]` (dimensionless) | n <= 1e6; finite s >= 0, b in [0, 1e7] | 4.052e+00 | 1.239e+01 |
| `cls_upper_limit` | Signal upper limit (expected events) | n <= 1e6; finite b in [0, 1e7], cl in (0, 1) | 2.218e+00 | 4.551e+00 |
| `cls_expected_limits` | Five signal limits (expected events) | finite b in (0, 1e7], cl in (0, 1) | 5.814e+00 | 6.916e+00 |
| `fc_acceptance` | `[n_low, n_high]` (`u32`, events) | finite mu, b >= 0, mu + b <= 1e7; cl in (0, 1) | 0.000e+00 | 0.000e+00 |
| `fc_interval` | `[mu_lo, mu_hi]` (expected events) | n <= 1e6; finite b, mu_max >= 0, step > 0; cl in (0, 1); mu_max / step <= 1e6; upper endpoint: NoValue | 0.000e+00 | 1.922e+02 |
| `p_value_from_q` | `[p, Z]` (probability, standard deviations) | finite q >= 0 | 7.258e+02 | 3.764e+00 |
| `p_value_q_tilde` | `[p, Z]` (probability, standard deviations) | finite q >= 0, mu_over_sigma > 0 | 2.202e+02 | 3.525e+01 |
| `cls_from_q` | Asymptotic CLs (dimensionless) | finite q, q_asimov >= 0; tiny denominator: NoValue | 5.478e+00 | 3.890e+00 |
| `expected_cls_limit` | Expected upper limit (same units as `sigma`) | finite sigma > 0, cl in (0, 1), n_sigma; tiny denominator: NoValue | 1.039e+01 | 1.384e+01 |
| `li_ma_z` | Signed `Z` (standard deviations) | n_on, n_off <= 1e6; finite alpha > 0 | 1.000e+06 | 1.678e+06 |
| `onoff_profile_b` | Profiled on-region background (expected events) | n_on, n_off <= 1e6; finite tau > 0, s >= 0 | 7.040e-01 | 1.093e+00 |
| `onoff_q` | Profile likelihood-ratio `q(s)` (dimensionless) | n_on, n_off <= 1e6; finite tau > 0, s >= 0 | 3.095e+09 | 8.389e+06 |
| `gross_vitells_p_global` | Global p-value bound (dimensionless) | finite q, n_ref, q_ref >= 0 | 7.318e+00 | 3.764e+00 |
| `trials_factor` | Global/local tail ratio (dimensionless) | finite q, n_ref, q_ref >= 0 | 2.005e+01 | 1.412e+01 |
| `sidak_p_global` | Global p-value (probability) | finite p_local in [0, 1], trials >= 1 | 8.551e-01 | 3.787e-01 |

## Handle errors and choose a float type

[`Error`](src/error.rs) is a non-exhaustive enum implementing `Display` and `core::error::Error`:

- `InvalidInput { name, reason }` identifies the first invalid argument. Counts are `u32`, at most
  `MAX_COUNT = 1_000_000`; Poisson means checked as means are in `[0, MAX_MEAN = 10_000_000]`.
  Confidence levels are finite and in `(0, 1)`.
- `NoValue { reason }` means valid inputs have no representable result or the search cannot finish
  within its bounds. This includes unusable CLs denominators, nonfinite intermediate results, and
  a Feldman-Cousins grid with no accepted point or an accepted upper endpoint.

Function-specific domains are recorded in [spec/](spec/) and each function's `# Errors` rustdoc.
In particular, Asimov and observed-count significances require positive background; `discovery_p_value`
requires a positive count, while `lr_discovery_z` accepts zero. `cls_expected_limits` requires positive
background. On/off exposure ratios and asymptotic `sigma` are positive; signals are nonnegative.
Feldman-Cousins requires positive `step` and `mu_max / step <= MAX_COUNT`.
`z_from_p` accepts p-values from the type's smallest positive normal value up to, but excluding, one;
outside this domain it returns `InvalidInput`. `discovery_p_value` returns `NoValue` if its computed
p-value falls outside that domain. Tail functions may return zero on underflow. Normal CDF and SF
accept infinite `z` and reject NaN. Sidak accepts `p_local` in `[0, 1]` and finite `trials >= 1`.

The sealed `Float` trait supports `f32` and `f64`. Select the type with a literal suffix such as
`3.2_f64` in the example, or `3.2_f32` for single precision. All transcendental operations use `libm`.
The library allocates nothing and forbids unsafe code. To use it without `std`, add
`default-features = false` to the dependency entry; the same public functions remain available.

## Check accuracy and validation

The committed [validation report](docs/validation-report.json) covers 30 functions in both float types: 532 f64 rows (94 error rows, 361 route X rows) and 517 f32 rows (97 error rows, 344 route X rows).
A row checks one output component or an expected error; these counts are not distinct experiments.
Route O uses mpmath at 60 digits of the stated operations; route S checks independent mathematics before fixture generation (Feldman-Cousins decisions use 30 digits).
Route X supplies scipy/numpy float64 comparisons where available; route P tests identities, monotonicity and round trips in [tests/](tests/).
The bound is per row, `|result - oracle| <= k * eps * scale`; the report's `worst` is error in units of `eps * scale`, not in units of the bound or a universal accuracy guarantee.
See [PLAN.md](PLAN.md) for route definitions and tolerance rules; `tools/gate.sh` replays fixtures, compares the report, tests no_std mode, and builds rustdoc.

## C library

The unpublished `capi/` library exposes 30 numerical functions in double and single precision
(60 C entry points), plus three utilities for error kinds, kind names and the version.
See [docs/c-api.md](docs/c-api.md) for building, linking, error details and a checked C99 example.

## JavaScript and WebAssembly

The unpublished WebAssembly module and private JavaScript wrapper expose all 30 numerical functions
in f64 and f32 for Node and browsers. See [docs/wasm.md](docs/wasm.md) for building,
loading, error handling and a Node example whose output the gate checks.

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- MATLAB/Octave functions expose the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).
- Perl binding: FFI::Platypus over the C library; see [docs/perl.md](docs/perl.md).

## Python

The unpublished `python/ricemath_phys_stats` package uses standard-library ctypes to call
the C library in f64 and f32. No wheel is published. See [docs/python.md](docs/python.md)
for setup, the API, thread behavior and a checked example.

## Citations and licence

The [specs](spec/) record the following citations. Every listed paper or report has `read: none`
and `locator: missing`: no source text was read to derive the formulas. The mathematics comes from
the normal and Poisson distributions and likelihood ratios, also recorded with `read: none`.

- Feldman, G. J. and Cousins, R. D. (1998), *Unified approach to the classical statistical analysis of small signals* — [Feldman-Cousins spec](spec/fc_poisson.yaml).
- Cowan, G., Cranmer, K., Gross, E. and Vitells, O. (2011), *Asymptotic formulae for likelihood-based tests of new physics* — [asymptotic spec](spec/asymptotic.yaml).
- Cowan, G. (2012), *Discovery sensitivity for a counting experiment with background uncertainty* (a note) — [Asimov spec](spec/asimov.yaml).
- Read, A. L. (2002), *Presentation of search results: the CLs technique* — [CLs spec](spec/cls.yaml).
- Li, T.-P. and Ma, Y.-Q. (1983), *Analysis methods for results in gamma-ray astronomy* — [on/off spec](spec/onoff.yaml).
- Gross, E. and Vitells, O. (2010), *Trial factors for the look elsewhere effect in high energy physics* — [look-elsewhere spec](spec/lee.yaml).
- Loader, C. (2000), *Fast and accurate computation of binomial probabilities* — [Poisson spec](spec/poisson.yaml).
- Garwood, F. (1936), *Fiducial limits for the Poisson distribution* — [classical limits spec](spec/limits.yaml).

The specs also cite mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause), `read: none`:
called for reference values, source not read. Their locators identify routes O/S and X.
[PROVENANCE.md](PROVENANCE.md) records source use; [NOTICE](NOTICE) records third-party material.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
Development cycle dev-002 starts from main commit cc6ec0c1cda13bb0b8c6a6bd17337f064f9250a7.
