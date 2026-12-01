//! Asymptotic p-values of profile-likelihood test statistics (the half-chi-square laws of
//! Wilks and Wald): the p-value of `q0` or `q_mu`, of `q~_mu` with its boundary, the
//! asymptotic `CLs` from `q_mu` and its Asimov value, and the expected `CLs` limit bands.
//!
//! Status: planned. Row `ASYMPTOTIC-PROFILE-LIKELIHOOD` writes this module and its test file
//! `tests/asymptotic.rs`, and sets `status: implemented` in `spec/asymptotic.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn p_value_from_q<T: Float>(q: T) -> Result<[T; 2], Error>
//! pub fn p_value_q_tilde<T: Float>(q: T, mu_over_sigma: T) -> Result<[T; 2], Error>
//! pub fn cls_from_q<T: Float>(q: T, q_asimov: T) -> Result<T, Error>
//! pub fn expected_cls_limit<T: Float>(sigma: T, cl: T, n_sigma: T) -> Result<T, Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `q` with
//! `check_nonneg("q", ..)`; `mu_over_sigma` with `check_positive("mu_over_sigma", ..)`;
//! `q_asimov` with `check_nonneg("q_asimov", ..)`; `sigma` with `check_positive("sigma", ..)`,
//! `cl` with `check_level("cl", ..)`, `n_sigma` with `check_finite("n_sigma", ..)`.
//!
//! Mathematics (design point P13 of `PLAN.md`): with one parameter of interest and large
//! samples, `q0` and `q_mu` follow a half chi-square law, so `p = 1 - Phi(sqrt q)`. The
//! statistic `q~_mu` with the boundary `mu_hat >= 0` has `p = 1 - Phi(sqrt q)` for
//! `q <= mu^2 / sigma^2` and `p = 1 - Phi((q + mu^2 / sigma^2) / (2 mu / sigma))` above.
//! The asymptotic `CLs = (1 - Phi(sqrt q_mu)) / Phi(sqrt q_mu,A - sqrt q_mu)`; the expected
//! limit for the band `N` is `mu_up = sigma (Phi^-1(1 - alpha Phi(N)) + N)`.
//!
//! Method (the fixtures were measured with this operation order; `sf` is
//! `crate::normal::sf`, `normal_cdf` and `z_from_p` are in `crate::normal`):
//!
//! 1. `p_value_from_q`: `z = sqrt(q)`; result `[sf(z), z]`.
//! 2. `p_value_q_tilde`: `r = mu_over_sigma * mu_over_sigma`; `z = sqrt(q)` when `q <= r`,
//!    else `z = (q + r) / (2 * mu_over_sigma)` (not finite: `Error::NoValue`); result
//!    `[sf(z), z]` (`z` is the equivalent one-sided significance).
//! 3. `cls_from_q`: `a = sqrt(q)`, `clsb = sf(a)`, `clb = normal_cdf(sqrt(q_asimov) - a)`;
//!    when `clb` is below `T::MIN_POSITIVE`: `Error::NoValue`; result `clsb / clb` (not
//!    finite: `Error::NoValue`).
//! 4. `expected_cls_limit`: `alpha = 1 - cl`, `p = alpha * normal_cdf(n_sigma)`; when `p` is
//!    below `T::MIN_POSITIVE` or not below 1: `Error::NoValue`; result
//!    `sigma * (z_from_p(p) + n_sigma)` (not finite: `Error::NoValue`).
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, `args` = the inputs in the
//! order of the signature (`c.arg(i)`); result vectors `[p, z]` or `[value]`.
