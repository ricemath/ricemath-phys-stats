//! The significance of an observed count `n` over a known background `b`: the Poisson
//! p-value and its significance, the likelihood-ratio significance, and the count needed for
//! a discovery at a given significance.
//!
//! Status: planned. Row `COUNTING-SIGNIFICANCE` writes this module and its test file
//! `tests/counting.rs`, and sets `status: implemented` in `spec/counting.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn discovery_p_value<T: Float>(n: u32, b: T) -> Result<[T; 2], Error>
//! pub fn lr_discovery_z<T: Float>(n: u32, b: T) -> Result<T, Error>
//! pub fn discovery_count<T: Float>(b: T, z: T) -> Result<u32, Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `crate::error`):
//! `discovery_p_value`: `n` at least 1 and at most `MAX_COUNT` (both
//! `crate::error::invalid("n", ..)`), then `b`: `check_positive("b", ..)` and
//! `check_mean("b", ..)`. `lr_discovery_z`: `check_count("n", ..)`, then `b` as above.
//! `discovery_count`: `b` as above, then `check_positive("z", ..)`.
//!
//! Mathematics (design point P10 of `PLAN.md`): the p-value of `n` is `p = P(N >= n; b)`
//! and `Z = Phi^-1(1 - p)`; the likelihood-ratio significance is the signed root of
//! `q0 = 2 (n ln(n / b) - n + b) = 2 b h(x)`, `x = (n - b) / b`, `h(x) = (1 + x) ln(1 + x) - x`.
//!
//! Method (the fixtures were measured with this operation order):
//!
//! 1. `discovery_p_value`: `p = crate::poisson::sf(n, b)`; when `p` is below
//!    `T::MIN_POSITIVE` or not below 1: `Error::NoValue`; else `[p, z_from_p(p)]` with
//!    `crate::normal::z_from_p`.
//! 2. `lr_discovery_z`: `n = 0` gives `-sqrt(2 * b)`. Else `x = (T::from_u32(n) - b) / b`
//!    (not finite: `Error::NoValue`), `z = sqrt(2 * (b * h(x)))` (not finite:
//!    `Error::NoValue`), negated when `x < 0`. Write `h` and its helper `g` as private
//!    functions of this module, exactly as the module doc of `src/asimov.rs` states them
//!    (the series of `g` for `|x| <= 0.5`; `h` by `x * x + (1 + x) * g(x)` for `|x| <= 0.5`,
//!    `(1 + x) * ln_1p(x) - x` above, 1 for `x <= -1`). Do not call `crate::asimov`.
//! 3. `discovery_count`: `p0 = crate::normal::sf(z)`. `hi = 1`, `lo = 0`; while
//!    `crate::poisson::sf(hi, b) > p0`: `lo = hi`, `hi = 2 * hi` (when `hi > MAX_COUNT`:
//!    `Error::NoValue`). Then while `hi - lo > 1`: `mid = lo + (hi - lo) / 2`;
//!    `sf(mid, b) <= p0` gives `hi = mid`, else `lo = mid`. The result is `hi`: the smallest
//!    `n >= 1` with `P(N >= n; b) <= Q(z)`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `args` = `n, b` (read with
//! `c.count(0)` and `c.arg(1)`) or `b, z` for `discovery_count`. Result vectors `[p, z]`,
//! `[z]` and `[n]` (the test converts the count with `T::from_u32`; its rows have scale 0,
//! so the count must be exact).
