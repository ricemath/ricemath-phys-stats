# ricemath-phys-stats

Rust statistics for engineers and scientists analysing Poisson counting experiments: unit-free probabilities, Gaussian and Asimov significances, CLs limits, Feldman-Cousins intervals, and Li-Ma on/off significance.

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

These guide paths are reserved for upcoming documentation; the function index below covers the current API.

## Install and compute a discovery significance

The package is not published; `Cargo.toml` keeps `publish = false`. In a local consumer's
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

## Find a function

Every function below is re-exported at the crate root. All return `Result<value, Error>`.
Counts and expected counts are dimensionless event numbers. Probabilities, confidence levels,
likelihood-ratio statistics and exposure ratios are dimensionless. `Z` is a one-sided Gaussian
significance in standard deviations (often called sigma), with `p = 1 - Phi(Z)`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `normal_sf` | `Q(z)` (probability) | `z` (standard deviations) | Standard normal upper tail, `P(Z >= z)`. |
| `normal_cdf` | `Phi(z)` (probability) | `z` (standard deviations) | Standard normal lower tail, `P(Z <= z)`. |
| `z_from_p` | `Z` (standard deviations) | `p` (probability) | Inverts the one-sided upper tail; negative for `p > 0.5`. |
| `poisson_pmf` | `P(N = n)` (probability) | `n` (events), `mu` (expected events) | Saddle-point form associated with Loader. |
| `poisson_cdf` | `P(N <= n)` (probability) | `n` (events), `mu` (expected events) | Inclusive lower tail. |
| `poisson_sf` | `P(N >= n)` (probability) | `n` (events), `mu` (expected events) | Inclusive upper tail; includes `n`. |
| `upper_limit` | Upper mean (expected events) | `n` (events), `cl` (confidence level) | One-sided classical Poisson limit without background. |
| `lower_limit` | Lower mean (expected events) | `n` (events), `cl` (confidence level) | One-sided classical limit; zero for zero observed events. |
| `central_interval` | `[mu_lo, mu_up]` (expected events) | `n` (events), `cl` (confidence level) | Central Garwood interval with equal tail probabilities. |
| `asimov_discovery_z` | Median discovery `Z` (standard deviations) | `s`, `b` (expected events) | Asimov data, known background; Cowan et al. |
| `asimov_discovery_z_unc` | Median discovery `Z` (standard deviations) | `s`, `b`, `sigma_b` (expected events) | Absolute background uncertainty `sigma_b`; zero gives the known-background form. |
| `asimov_exclusion_z` | Median exclusion `Z` (standard deviations) | `s`, `b` (expected events) | Asimov exclusion with known background. |
| `discovery_p_value` | `[p, Z]` (probability, standard deviations) | `n` (events), `b` (expected events) | Exact Poisson upper tail and its Gaussian equivalent. |
| `lr_discovery_z` | Signed `Z` (standard deviations) | `n` (events), `b` (expected events) | Signed likelihood-ratio root; deficits give negative values. |
| `discovery_count` | Smallest `n` (`u32`, events) | `b` (expected events), `z` (standard deviations) | Smallest count whose exact tail reaches the target significance. |
| `cls_values` | `[CLs+b, CLb, CLs]` (dimensionless) | `n` (events), `s`, `b` (expected events) | Lower-tail probabilities and their ratio; Read's CLs method. |
| `cls_upper_limit` | Signal upper limit (expected events) | `n` (events), `b` (expected events), `cl` (confidence level) | Solves `CLs = 1 - cl`. |
| `cls_expected_limits` | Five signal limits (expected events) | `b` (expected events), `cl` (confidence level) | Background Poisson quantiles for bands `-2, -1, 0, +1, +2` sigma. |
| `fc_acceptance` | `[n_low, n_high]` (`u32`, events) | `mu`, `b` (expected events), `cl` (confidence level) | Feldman-Cousins acceptance interval at a fixed signal mean. |
| `fc_interval` | `[mu_lo, mu_hi]` (expected events) | `n` (events), `b`, `step`, `mu_max` (expected events), `cl` (confidence level) | First and last accepted signal grid points; grid resolution matters. |
| `p_value_from_q` | `[p, Z]` (probability, standard deviations) | `q` (dimensionless statistic) | Half-chi-square law for `q0` or `q_mu`; `Z = sqrt(q)`. |
| `p_value_q_tilde` | `[p, Z]` (probability, standard deviations) | `q`, `mu_over_sigma` (dimensionless) | Boundary-adjusted law for `q~_mu`. |
| `cls_from_q` | Asymptotic CLs (dimensionless) | `q`, `q_asimov` (dimensionless statistics) | Observed and Asimov profile-likelihood statistics. |
| `expected_cls_limit` | Expected upper limit (same units as `sigma`) | `sigma` (parameter uncertainty), `cl` (confidence level), `n_sigma` (standard deviations) | One expected asymptotic band; units follow the parameter of interest. |
| `li_ma_z` | Signed `Z` (standard deviations) | `n_on`, `n_off` (events), `alpha` (dimensionless ratio) | Li-Ma significance; expected on-region background is `alpha * n_off`. |
| `onoff_profile_b` | Profiled on-region background (expected events) | `n_on`, `n_off` (events), `tau` (dimensionless ratio), `s` (expected events) | Model: `n_on ~ Pois(s+b)`, `n_off ~ Pois(tau*b)`; `tau = 1/alpha`. |
| `onoff_q` | Profile likelihood-ratio `q(s)` (dimensionless) | `n_on`, `n_off` (events), `tau` (dimensionless ratio), `s` (expected events) | Twice the log-likelihood difference from the best fit. |
| `gross_vitells_p_global` | Global p-value bound (dimensionless) | `q`, `q_ref` (dimensionless statistics), `n_ref` (expected up-crossings) | Gross-Vitells, one search parameter and one degree of freedom; bound can exceed one. |
| `trials_factor` | Global/local tail ratio (dimensionless) | `q`, `q_ref` (dimensionless statistics), `n_ref` (expected up-crossings) | Uses the Gross-Vitells bound. |
| `sidak_p_global` | Global p-value (probability) | `p_local` (probability), `trials` (dimensionless number) | Sidak correction for independent trials. |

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
