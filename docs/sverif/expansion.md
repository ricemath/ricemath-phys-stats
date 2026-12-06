# Expansion scope for after release 0.1 (SVERIF 3)

Docs only. No code, no fixture and no spec/ file is changed. Crate: `ricemath-phys-stats`, shelf row STAT-4.
Sources read: `PLAN.md` ("Scope of release 0.1" and its list of later items), `spec/`, the `pub use` lines
of `src/lib.rs`, `PROVENANCE.md`. No upstream source text was read and no download was tried:
`SKIPPED: upstream docstring check at the pinned versions (no network use in this row)`. Where a source is a
paper, the locator is not yet read; the row that starts the work reads it first (spec `locator: "missing"`).
No reference value is typed here; every value comes from the oracle generators.

## Terms

- Oracle route: O (mpmath, 60 digits), X (scipy/numpy float64), P (property test in the test file).
- Size: rows of size m for the Rust function with spec, oracle and fixtures. Each done-bar binding (C, wasm,
  Go, ctypes, pyo3) adds work, shown as `+B` (about 1 row for all five bindings of one function).
- Kind: C = convenience, S = sibling (PLAN.md later list), A = adjacent.
- Licence: the oracle tools are BSD-3-Clause; the other sources are papers or textbooks. No code is ported.

## Candidates

| # | Kind | Name and signature sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|------|---------------------------|------------------------------|--------------------|--------|------|-------|
| 1 | C | `z_from_p_two_sided<T>(p: T) -> Result<T,Error>` and `p_two_sided_from_z(z)` | Two-sided p-values are the usual report of a measurement (frequent use) | Textbook normal law; none | O, X (`scipy.stats.norm.isf(p/2)`) | 1 + B | none; reuse `z_from_p` |
| 2 | C | `asimov_required_signal<T>(b: T, z: T) -> Result<T,Error>` | Users have a target Z and want the signal that reaches it (inverse of `asimov_discovery_z`) | Cowan et al. 2011 (paper) | O | 1 + B | root search from `solve.rs` |
| 3 | C | `asimov_required_background<T>(s: T, z: T) -> Result<T,Error>` | Largest background allowed for a signal and a Z (inverse form) | Cowan et al. 2011 | O | 1 | as 2; may share its row |
| 4 | C | `li_ma_z_from_tau<T>(n_on: u32, n_off: u32, tau: T)` | Users hold the exposure ratio tau, not alpha = 1/tau (other common normalisation) | Li and Ma 1983 (paper) | O, P (equals `li_ma_z` at alpha = 1/tau) | 1 | none |
| 5 | C | `discovery_p_value_batch<T>(n: &[u32], b: T, out: &mut [[T;2]])` | Scan over bins without a loop in each binding (batch form; caller buffer, no allocation) | as `discovery_p_value` | P (equals single calls) | 1 + B | slice rule for the bindings (owner check) |
| 6 | C | `poisson_cdf_range<T>(n_lo: u32, n_hi: u32, mu: T)` | Probability of a count window without cancellation (frequent use) | Textbook | O, X | 1 | none |
| 7 | S | `fc_interval_gauss<T>(x: T, sigma: T, cl: T) -> Result<[T;2],Error>` (mean >= 0) | PLAN.md: Gaussian with a physical boundary is a later row; still holds, closed form, no grid | Feldman and Cousins 1998 (paper) | O, P (interval never empty) | 2 + B | read the paper first |
| 8 | S | `fc_interval_unc<T>(n: u32, b: T, sigma_b: T, cl: T, step: T, mu_max: T)` | PLAN.md: background uncertainty is later; holds | Feldman and Cousins 1998; Cousins and Highland 1992 (papers) | O (quadrature, 60 digits) | 3 + B | owner decision on the method; quadrature helper |
| 9 | S | `gross_vitells_p_global_dof<T>(q: T, s: u32, n_ref: T, q_ref: T)` | PLAN.md: bound for s degrees of freedom is later; holds | Gross and Vitells 2010 (paper) | O, X (`scipy.stats.chi2.sf`) | 2 + B | chi-square survival function |
| 10 | S | `gross_vitells_p_global_2d<T>(...)`, Euler-characteristic form | PLAN.md: two-dimensional form is later; holds | Gross and Vitells 2010 | O | 3 | research; may need its own crate |
| 11 | S | `asimov_exclusion_z_unc<T>(s: T, b: T, sigma_b: T)` | PLAN.md: exclusion with background uncertainty is later; holds; sibling of the discovery form | Cowan et al. 2011 | O | 2 | none |
| 12 | S | `bayes_upper_limit_flat<T>(n: u32, b: T, cl: T)` | PLAN.md: Bayesian limits with other priors are later; flat prior with background is the base case | Textbook (source to choose) | O | 2 | owner decision on priors |
| 13 | S | `onoff_z_binomial<T>(n_on: u32, n_off: u32, tau: T)` (Z_Bi) | PLAN.md: needs the incomplete beta function; holds | Paper (Cousins, Linnemann, Tucker 2008; not read) | O, X (`scipy.special.betainc`) | 3 + B | incomplete beta helper |
| 14 | A | `wilson_interval<T>(k: u32, n: u32, cl: T) -> Result<[T;2],Error>` | Efficiency with a binomial error is the next question after counts (frequent use) | Textbook; closed form | O, X (`scipy.stats.binomtest`) | 1 + B | none; this crate should own it |
| 15 | A | `clopper_pearson_interval<T>(k: u32, n: u32, cl: T)` | Exact binomial interval, same use as 14 | Textbook | O, X (`scipy.stats.beta.ppf`) | 2 | incomplete beta (as 13); this crate or a distributions crate |
| 16 | A | `chi2_sf<T>(x: T, ndf: u32)` | p-value of a goodness of fit; needed by 9 | Textbook | O, X | 2 + B | a distributions crate should own it; private helper here if 9 goes first |
| 17 | A | `combine_poisson_channels` (summed log-likelihood of several counts) | Combining channels is the first step beyond one count | Cowan et al. 2011 | O | 2 | a likelihood-fit crate should own it (the pyhf field) |

No Petri change, no tool change and no lint change is needed by any candidate. No data with its own
source terms is used, so no owner check of data terms is needed.

## Ranked list (best use per size first) and what must be decided

1. `z_from_p_two_sided` (draft `proposed/normal_two_sided.yaml`): decide the names, and whether p = 0 is an error (follow `z_from_p`).
2. `asimov_required_signal` (draft `proposed/asimov_required.yaml`): decide the search bracket and the error for an unreachable Z; decide whether row 3 joins it.
3. `wilson_interval` (draft `proposed/wilson_interval.yaml`): decide that this crate owns it, and that the first row has no continuity correction.
4. `fc_interval_gauss` (draft `proposed/fc_gauss_boundary.yaml`): read the paper first; decide the output where the lower end is 0.
5. `bayes_upper_limit_flat` (draft `proposed/bayes_upper_flat.yaml`): decide that the flat prior is the only prior of the first row.
6. `li_ma_z_from_tau` (4): decide if a new name is worth it or a doc example of `li_ma_z` is enough.
7. `asimov_exclusion_z_unc` (11): decide the formula after reading Cowan et al. 2011.
8. `poisson_cdf_range` (6): decide the error for `n_lo > n_hi`.
9. `discovery_p_value_batch` (5): decide the slice rule across the bindings first.
10. `gross_vitells_p_global_dof` (9): decide who owns `chi2_sf`.
11. `onoff_z_binomial` (13) and `clopper_pearson_interval` (15): decide on one incomplete beta helper for both.
12. `fc_interval_unc` (8): decide the method (profile or Cousins-Highland).
13. `asimov_required_background` (3), `chi2_sf` (16), `gross_vitells_p_global_2d` (10), `combine_poisson_channels` (17): later; ownership or research first.
