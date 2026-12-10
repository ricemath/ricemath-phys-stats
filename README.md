# ricemath-phys-stats

This Rust crate calculates statistics for Poisson counting experiments.
It is for engineers and scientists who count events over a background.
It gives unit-free probabilities, Gaussian and Asimov significances, CLs limits, Feldman-Cousins intervals and Li-Ma on/off significance.
The methods come from the normal and Poisson distributions and from likelihood ratios.

- `no_std`: the library works without `std`.
- No allocation: the library allocates nothing.
- No unsafe code: the library forbids unsafe code.
- `f32` and `f64`: every function works with both float types.
- All transcendental operations use `libm`.

## Install

```sh
cargo add ricemath-phys-stats
```

Or add this line to the `[dependencies]` of your `Cargo.toml`:

```toml
ricemath-phys-stats = "0.1"
```

For `no_std`, add `default-features = false` to the dependency entry. The same public functions stay available.

## Example

This example uses an observed count over a known background.
It calculates the exact Poisson p-value and its one-sided Gaussian significance.
The block is the body of a function that returns `Result<(), Error>`.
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

The observed count is 10 events. The background mean is 3.2 expected events.
The last calculation is a classical upper limit for zero observed events at confidence level 0.9.
It does not subtract a background. See the [counting rustdoc](src/counting.rs) and the [limits rustdoc](src/limits.rs).

For an Asimov example, `ricemath_phys_stats::asimov_discovery_z(10.0_f64, 100.0)?` gives the median discovery significance.
The inputs are 10 expected signal events over 100 expected background events. The result is about 0.984 standard deviations.
The background is known.

## What you can calculate

- [Convert Gaussian p-values and one-sided significances](docs/guide/gaussian-p-values-and-significances.md).
- [Calculate Poisson probabilities and Garwood confidence limits](docs/guide/poisson-probabilities-and-confidence-limits.md).
- [Calculate Asimov discovery and exclusion significance](docs/guide/asimov-discovery-and-exclusion-significance.md), also discovery with background uncertainty.
- [Test an observed count against a known background](docs/guide/observed-count-significance.md), or find the count that discovery needs.
- [Calculate CLs signal limits and expected bands](docs/guide/cls-signal-limits-and-expected-bands.md).
- [Calculate Feldman-Cousins Poisson intervals](docs/guide/feldman-cousins-poisson-intervals.md) with known background on a caller grid.
- [Convert asymptotic profile-likelihood statistics to p-values](docs/guide/asymptotic-profile-likelihood-p-values.md), CLs and expected limits.
- [Calculate Li-Ma significance and on/off profile likelihood](docs/guide/li-ma-on-off-profile-likelihood.md).
- [Correct for the look-elsewhere effect](docs/guide/look-elsewhere-global-p-values.md) with Gross-Vitells or Sidak.

Use the [guide index and question map](docs/guide/index.md) to choose a function.

## Find a function

The crate root re-exports every function below. All functions return `Result<value, Error>`.
Counts and expected counts are dimensionless event numbers.
Probabilities, confidence levels, likelihood-ratio statistics and exposure ratios are dimensionless.
`Z` is a one-sided Gaussian significance in standard deviations (sigma), with `p = 1 - Phi(Z)`.

The summaries and short ranges follow [spec/](spec/).
The two error columns copy `worst` from [the validation report](docs/validation-report.json).
This value is the maximum route O error in units of `eps * scale` across the fixture outputs.
`eps` is for the stated float type. These are measured errors, not fixture bounds (see the validation section).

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

[`Error`](src/error.rs) is a non-exhaustive enum. It implements `Display` and `core::error::Error`.

- `InvalidInput { name, reason }` names the first invalid argument.
  Counts are `u32`, at most `MAX_COUNT = 1_000_000`.
  Poisson means that the library checks as means are in `[0, MAX_MEAN = 10_000_000]`.
  Confidence levels are finite and in `(0, 1)`.
- `NoValue { reason }` means that valid inputs have no representable result, or that the search cannot finish in its bounds.
  Examples are unusable CLs denominators and nonfinite intermediate results.
  A Feldman-Cousins grid with no accepted point or with an accepted upper endpoint also gives `NoValue`.

[spec/](spec/) and the `# Errors` rustdoc of each function record the function-specific domains.
Asimov and observed-count significances need a positive background.
`discovery_p_value` needs a positive count. `lr_discovery_z` accepts zero.
`cls_expected_limits` needs a positive background.
On/off exposure ratios and asymptotic `sigma` are positive. Signals are nonnegative.
Feldman-Cousins needs a positive `step` and `mu_max / step <= MAX_COUNT`.
`z_from_p` accepts p-values from the smallest positive normal value of the type up to one, without one.
Outside this domain it returns `InvalidInput`.
`discovery_p_value` returns `NoValue` if its p-value is outside that domain.
Tail functions can return zero on underflow.
Normal CDF and SF accept infinite `z` and reject NaN.
Sidak accepts `p_local` in `[0, 1]` and finite `trials >= 1`.

The sealed `Float` trait supports `f32` and `f64`.
Select the type with a literal suffix: `3.2_f64` as in the example, or `3.2_f32` for single precision.

## Check accuracy and validation

The [validation report](docs/validation-report.json) covers 30 functions in both float types.
It has 532 f64 rows (94 error rows, 361 route X rows) and 517 f32 rows (97 error rows, 344 route X rows).
A row checks one output component or one expected error. These counts are not distinct experiments.
Route O uses mpmath at 60 digits of the stated operations.
Route S checks independent mathematics before fixture generation (Feldman-Cousins decisions use 30 digits).
Route X gives scipy/numpy float64 comparisons where they are available.
Route P tests identities, monotonicity and round trips in [tests/](tests/).
The bound is per row: `|result - oracle| <= k * eps * scale`.
The `worst` value of the report is error in units of `eps * scale`.
It is not in units of the bound, and it is not a universal accuracy guarantee.
[PLAN.md](PLAN.md) gives the route definitions and tolerance rules.
`tools/gate.sh` replays fixtures, compares the report, tests no_std mode and builds rustdoc.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathphysstats`, with a pyo3 module as the first choice).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains the C library (`capi/`): 30 functions as 60 C entry points, plus three utilities.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module and a JavaScript wrapper for WebAssembly and JavaScript.
Install the JavaScript package from npm:

```sh
npm install @ricemath/phys-stats
```

Use Node 22 or later.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `physstats`, standard library only).
Install: `go get ricemath.com/phys-stats@latest`. Documentation: https://pkg.go.dev/ricemath.com/phys-stats
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (FFI::Platypus).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in over the WebAssembly module for Excel.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (64-bit Excel for Windows).
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (one MEX gateway).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record the citations below. Every listed paper or report has `read: none` and `locator: missing`.
No source text was read to get the formulas. The mathematics comes from the normal and Poisson distributions and likelihood ratios.
The specs also record these with `read: none`.

- Feldman, G. J. and Cousins, R. D. (1998), *Unified approach to the classical statistical analysis of small signals* — [Feldman-Cousins spec](spec/fc_poisson.yaml).
- Cowan, G., Cranmer, K., Gross, E. and Vitells, O. (2011), *Asymptotic formulae for likelihood-based tests of new physics* — [asymptotic spec](spec/asymptotic.yaml).
- Cowan, G. (2012), *Discovery sensitivity for a counting experiment with background uncertainty* (a note) — [Asimov spec](spec/asimov.yaml).
- Read, A. L. (2002), *Presentation of search results: the CLs technique* — [CLs spec](spec/cls.yaml).
- Li, T.-P. and Ma, Y.-Q. (1983), *Analysis methods for results in gamma-ray astronomy* — [on/off spec](spec/onoff.yaml).
- Gross, E. and Vitells, O. (2010), *Trial factors for the look elsewhere effect in high energy physics* — [look-elsewhere spec](spec/lee.yaml).
- Loader, C. (2000), *Fast and accurate computation of binomial probabilities* — [Poisson spec](spec/poisson.yaml).
- Garwood, F. (1936), *Fiducial limits for the Poisson distribution* — [classical limits spec](spec/limits.yaml).

The specs also cite mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause) with `read: none`.
The library calls them for reference values. Their source was not read. Their locators identify routes O/S and X.
[PROVENANCE.md](PROVENANCE.md) records source use. [NOTICE](NOTICE) records third-party material.

Licence: MIT OR Apache-2.0, as [Cargo.toml](Cargo.toml) declares.
