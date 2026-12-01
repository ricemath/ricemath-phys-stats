//! Asimov significances of a counting experiment: the median discovery significance of a
//! signal `s` over a known background `b`, the same with a background uncertainty `sigma_b`,
//! and the median exclusion significance.
//!
//! Status: planned. Row `ASIMOV-SIGNIFICANCE` writes this module and its test file
//! `tests/asimov.rs`, and sets `status: implemented` in `spec/asimov.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn asimov_discovery_z<T: Float>(s: T, b: T) -> Result<T, Error>
//! pub fn asimov_discovery_z_unc<T: Float>(s: T, b: T, sigma_b: T) -> Result<T, Error>
//! pub fn asimov_exclusion_z<T: Float>(s: T, b: T) -> Result<T, Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `s` finite and at least 0
//! (`check_nonneg("s", ..)`), `b` finite and above 0 (`check_positive("b", ..)`), `sigma_b`
//! finite and at least 0 (`check_nonneg("sigma_b", ..)`).
//!
//! Mathematics (design point P9 of `PLAN.md`): with `x = s / b`, the discovery significance
//! is `Z0 = sqrt(2 b h(x))`, `h(x) = (1 + x) ln(1 + x) - x`, and the exclusion significance
//! is `Z1 = sqrt(-2 b g(x))`, `g(x) = ln(1 + x) - x`. With a background uncertainty (the
//! profile likelihood of `n ~ Pois(s + b)`, `m ~ Pois(tau b)`, `tau = b / sigma_b^2`, at the
//! Asimov data `n = s + b`, `m = tau b`):
//! `Z0^2 / 2 = (s + b) ln(1 + A) - C ln(1 + B)` with `D = b^2 + (s + b) sigma_b^2`,
//! `A = s b / D`, `B = sigma_b^2 s / (b (b + sigma_b^2))`, `C = b^2 / sigma_b^2`.
//!
//! Method (the fixtures were measured with this operation order; write `g` and `h` as private
//! functions of this module):
//!
//! 1. `g(x)`: when `|x| <= 0.5`: `q = -x`, `pw = q * q`, `s = -(pw / 2)`; then for
//!    `k = 3, 4, ..., 200`: `pw = pw * q`, `t = pw / T::from(k)`, `s = s - t`, stop after the
//!    step where `|t| <= |s| eps`. Else `ln_1p(x) - x`.
//! 2. `h(x)`: `x <= -1` gives 1; `|x| <= 0.5` gives `x * x + (1 + x) * g(x)`; else
//!    `(1 + x) * ln_1p(x) - x`. (The direct form `(1 + x) ln(1 + x) - x` loses all digits for
//!    small `x`: the fixtures have `s / b = 1e-12`.)
//! 3. `asimov_discovery_z`: `x = s / b` (not finite: `Error::NoValue`), then
//!    `sqrt(2 * (b * h(x)))` (not finite: `Error::NoValue`).
//! 4. `asimov_exclusion_z`: `x = s / b` (as above), then `sqrt(-(2 * (b * g(x))))`.
//! 5. `asimov_discovery_z_unc`: `s2 = sigma_b * sigma_b`; when `s2 <= 0` (also by underflow)
//!    the result is `asimov_discovery_z(s, b)`. Else `sb = s + b`, `d = b * b + sb * s2`,
//!    `a = (s * b) / d`, `c = b + s2`, `bb = (s2 * s) / (b * c)`, `cc = (b * b) / s2`. When
//!    `s <= 0.5 * b`: `hh = s * b`, `lead = (hh * hh) / (d * c)`,
//!    `q2 = (lead + sb * g(a)) - cc * g(bb)` (the terms of first order cancel exactly in
//!    `lead`); else `q2 = sb * ln_1p(a) - cc * ln_1p(bb)`. Then `q2 = max(q2, 0)` and the
//!    result is `sqrt(2 * q2)` (not finite: `Error::NoValue`).
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, `args` = `s, b` or
//! `s, b, sigma_b` (read with `c.arg(i)`); result vector `[z]`.
