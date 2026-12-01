//! The on/off problem: a source region with `n_on` counts and a background region with
//! `n_off` counts, the background exposure ratio `alpha = 1 / tau`. The significance of
//! Li and Ma, the profiled background, and the profile likelihood ratio of a signal `s`.
//!
//! Status: planned. Row `ON-OFF-PROFILE-LIKELIHOOD` writes this module and its test file
//! `tests/onoff.rs`, and sets `status: implemented` in `spec/onoff.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn li_ma_z<T: Float>(n_on: u32, n_off: u32, alpha: T) -> Result<T, Error>
//! pub fn onoff_profile_b<T: Float>(n_on: u32, n_off: u32, tau: T, s: T) -> Result<T, Error>
//! pub fn onoff_q<T: Float>(n_on: u32, n_off: u32, tau: T, s: T) -> Result<T, Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `check_count("n_on", ..)`,
//! `check_count("n_off", ..)`, then `check_positive("alpha", ..)` or `check_positive("tau",
//! ..)` and `check_nonneg("s", ..)`.
//!
//! Mathematics (design point P14 of `PLAN.md`): the model `n_on ~ Pois(s + b)`,
//! `n_off ~ Pois(tau b)`. At `s` the best `b` (the root of the score equation) is the positive
//! root of `(1 + tau) b^2 + ((1 + tau) s - N) b - n_off s = 0`, `N = n_on + n_off`. The
//! statistic `q(s) = -2 ln(L(s, b(s)) / L(s_hat, b_hat))` is a sum of two terms
//! `n ln(n / e) - n + e = e h(n / e - 1)` (each at least 0), `h(x) = (1 + x) ln(1 + x) - x`.
//! The significance of Li and Ma is the signed root of `q(0)` with `tau = 1 / alpha`.
//!
//! Method (the fixtures were measured with this operation order; write `h` and its helper `g`
//! as private functions of this module, exactly as the module doc of `src/asimov.rs` states
//! them; do not call `crate::asimov`):
//!
//! 1. `li_ma_z`: `n_on + n_off = 0` gives 0. Else `xon = T::from_u32(n_on)`,
//!    `xoff = T::from_u32(n_off)`, `nn = xon + xoff`, `d = xon - alpha * xoff`,
//!    `e_on = (alpha * nn) / (1 + alpha)`, `e_off = nn / (1 + alpha)`,
//!    `x_on = d / (alpha * nn)`, `x_off = -d / nn` (no difference of two rounded expected
//!    counts), `t = e_on * h(x_on) + e_off * h(x_off)`, `z = sqrt(2 * t)` (not finite:
//!    `Error::NoValue`), negated when `d < 0`.
//! 2. `onoff_profile_b`: `xoff = T::from_u32(n_off)`, `nn = T::from_u32(n_on) + xoff`,
//!    `u = 1 + tau`, `bq = u * s - nn`, `disc = bq * bq + ((4 * u) * xoff) * s`,
//!    `r = sqrt(disc)`; `bq <= 0` gives `(r - bq) / (2 * u)`, else
//!    `((2 * xoff) * s) / (bq + r)` (no cancellation in either branch); not finite:
//!    `Error::NoValue`.
//! 3. `onoff_q`: `bb = onoff_profile_b(..)` (with its checks), `e1 = s + bb`,
//!    `e2 = tau * bb`; `term(n, e)` is `e` for `n = 0`, `Error::NoValue` for `e <= 0`, else
//!    `e * h((T::from_u32(n) - e) / e)`; result `2 * (term(n_on, e1) + term(n_off, e2))` (not
//!    finite: `Error::NoValue`).
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, `args` = `n_on, n_off, alpha`
//! or `n_on, n_off, tau, s` (counts with `c.count(i)`); result vector `[value]`.
