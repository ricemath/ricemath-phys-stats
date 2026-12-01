//! The `CLs` method for a Poisson count with a known background: the values `CLs+b`, `CLb`
//! and `CLs`, the `CLs` upper limit on the signal, and the expected limits (median and the
//! one- and two-sigma bands).
//!
//! Status: planned. Row `CLS-METHOD` writes this module and its test file `tests/cls.rs`, and
//! sets `status: implemented` in `spec/cls.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn cls_values<T: Float>(n: u32, s: T, b: T) -> Result<[T; 3], Error>
//! pub fn cls_upper_limit<T: Float>(n: u32, b: T, cl: T) -> Result<T, Error>
//! pub fn cls_expected_limits<T: Float>(b: T, cl: T) -> Result<[T; 5], Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `cls_values`:
//! `check_count("n", ..)`, `check_nonneg("s", ..)`, `check_mean("b", ..)`, then
//! `check_mean("s", s + b)`. `cls_upper_limit`: `check_count("n", ..)`, `check_mean("b", ..)`,
//! `check_level("cl", ..)`. `cls_expected_limits`: `check_positive("b", ..)`,
//! `check_mean("b", ..)`, `check_level("cl", ..)`.
//!
//! Mathematics (design point P11 of `PLAN.md`): `CLs+b = P(N <= n; s + b)`,
//! `CLb = P(N <= n; b)`, `CLs = CLs+b / CLb`. The upper limit at level `cl` is the `s` with
//! `CLs(s) = 1 - cl`. For a single count it equals the Bayesian upper limit with a flat prior
//! on `s >= 0` (the route S of the fixtures uses this).
//!
//! Method (the fixtures were measured with this operation order):
//!
//! 1. `cls_values`: `clsb = crate::poisson::cdf(n, s + b)`, `clb = cdf(n, b)`; when `clb` is
//!    below `T::MIN_POSITIVE`: `Error::NoValue`; result `[clsb, clb, clsb / clb]`.
//! 2. `cls_upper_limit`: `alpha = 1 - cl`; `clb = cdf(n, b)` (below `T::MIN_POSITIVE`:
//!    `Error::NoValue`); the root of `s -> cdf(n, s + b) / clb - alpha` by
//!    `crate::solve::root_decreasing` from `lo = 0` with the first probe `n + 1`.
//! 3. `cls_expected_limits`: `alpha = 1 - cl`. For the quantiles
//!    `q = normal_cdf(-2), normal_cdf(-1), 0.5, normal_cdf(1), normal_cdf(2)` (with
//!    `crate::normal::normal_cdf` of `-T::TWO`, `-T::ONE`, `T::ONE`, `T::TWO`): the count
//!    `n_q` is the smallest `n = 0, 1, 2, ...` with `cdf(n, b) >= q` (above `MAX_COUNT`:
//!    `Error::NoValue`); the result holds the limits of step 2 at `n_q` for the five
//!    quantiles in this order.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `args` = `n, s, b`, `n, b, cl`
//! or `b, cl` (counts with `c.count(i)`, the rest with `c.arg(i)`). Result vectors `[clsb, clb,
//! cls]`, `[s_up]` and the five limits.
