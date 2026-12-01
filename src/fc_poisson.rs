//! Feldman-Cousins intervals for the signal mean `mu` of a Poisson count with a known
//! background `b`: the acceptance interval of `n` for one `mu`, and the confidence interval of
//! `mu` for an observed `n` on a grid of `mu` values.
//!
//! Status: planned. Row `FELDMAN-COUSINS-POISSON` writes this module and its test file
//! `tests/fc_poisson.rs`, and sets `status: implemented` in `spec/fc_poisson.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn fc_acceptance<T: Float>(mu: T, b: T, cl: T) -> Result<[u32; 2], Error>
//! pub fn fc_interval<T: Float>(n: u32, b: T, cl: T, step: T, mu_max: T) -> Result<[T; 2], Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `fc_acceptance`:
//! `check_mean("mu", ..)`, `check_mean("b", ..)`, `check_mean("mu", mu + b)`,
//! `check_level("cl", ..)`. `fc_interval`: `check_count("n", ..)`, `check_mean("b", ..)`,
//! `check_level("cl", ..)`, `check_positive("step", ..)`, `check_nonneg("mu_max", ..)`, then
//! `mu_max / step <= MAX_COUNT` (else `crate::error::invalid("step", ..)`).
//!
//! Mathematics (design point P12 of `PLAN.md`): for the mean `m = mu + b`, the counts are
//! ranked by the likelihood ratio `R(n) = P(n; m) / P(n; max(n, b))` (the best physical
//! signal is `max(0, n - b)`), and the acceptance interval holds the counts of the highest
//! rank until their probability is at least `cl`. `R` has one maximum (at `floor(m)` or
//! `floor(m) + 1`) and the interval grows from it. The confidence interval of `n` is the set
//! of grid values `mu_k = k * step` whose acceptance interval holds `n`.
//!
//! Method (the fixtures were checked with this method; write each helper as a private
//! function of this module; `p(k, m)` is the crate-internal `crate::poisson::pmf`, which has
//! no input checks):
//!
//! 1. `fc_acceptance`: when `m <= 0`, `[0, 0]`. Else `k0 = count_floor(m)`: the largest
//!    count `k <= MAX_MEAN` with `T::from_u32(k) <= m`, by bisection over the counts (no
//!    float-to-integer cast). `R(k) = p(k, m) / p(k, max(T::from_u32(k), b))`. Start at
//!    `k0` when `R(k0) >= R(k0 + 1)`, else at `k0 + 1`; `n1 = n2 = start`, `sum = p(start, m)`.
//!    While `sum < cl`: the left candidate `n1 - 1` (only when `n1 > 0`) and the right
//!    candidate `n2 + 1`; take the left one when it exists and `R(n1 - 1) >= R(n2 + 1)`, else
//!    the right one; add its `p(., m)` to `sum`. The result is `[n1, n2]`.
//! 2. `fc_interval`: for `k = 0, 1, 2, ...` while `mu_k = T::from_u32(k) * step <= mu_max`:
//!    test `n1 <= n <= n2` with `[n1, n2] = fc_acceptance(mu_k, b, cl)`. `k_lo` is the first
//!    and `k_hi` the last `k` that holds `n`. No `k` holds `n`, or `k_hi` is the last grid
//!    point (the upper end is not reached below `mu_max`): `Error::NoValue`. The result is
//!    `[T::from_u32(k_lo) * step, T::from_u32(k_hi) * step]`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `args` = `mu, b, cl` or
//! `n, b, cl, step, mu_max`. Result vectors `[n1, n2]` (the test converts the counts with
//! `T::from_u32`) and `[mu_lo, mu_hi]`. A row has an exact bound, or a bound of one count or
//! one grid step where the oracle found a decision closer than its margin (the fixture
//! header).
