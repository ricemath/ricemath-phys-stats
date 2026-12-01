//! The look-elsewhere effect: the global p-value of a search over one parameter by the
//! up-crossing bound of Gross and Vitells, its trials factor, and the global p-value of `N`
//! independent trials (Sidak).
//!
//! Status: planned. Row `LOOK-ELSEWHERE` writes this module and its test file `tests/lee.rs`,
//! and sets `status: implemented` in `spec/lee.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn gross_vitells_p_global<T: Float>(q: T, n_ref: T, q_ref: T) -> Result<T, Error>
//! pub fn trials_factor<T: Float>(q: T, n_ref: T, q_ref: T) -> Result<T, Error>
//! pub fn sidak_p_global<T: Float>(p_local: T, trials: T) -> Result<T, Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `check_nonneg("q", ..)`,
//! `check_nonneg("n_ref", ..)`, `check_nonneg("q_ref", ..)`. `sidak_p_global`: `p_local`
//! finite and in `[0, 1]` (`crate::error::invalid("p_local", ..)`), `trials` finite and at
//! least 1 (`invalid("trials", ..)`).
//!
//! Mathematics (design point P15 of `PLAN.md`): for a test statistic `q` with one degree of
//! freedom (one-sided, local p-value `p_local = 1 - Phi(sqrt q)`), the global p-value is at
//! most `p_local + E[N(q)]`, the expected number of up-crossings of the level `q`, and
//! `E[N(q)] = n_ref exp(-(q - q_ref) / 2)` from the count `n_ref` at a low reference level
//! `q_ref`. The trials factor is `p_global / p_local`. For `N` independent trials,
//! `p_global = 1 - (1 - p_local)^N`.
//!
//! Method (the fixtures were measured with this operation order):
//!
//! 1. `gross_vitells_p_global`: `p_local = crate::normal::sf(sqrt(q))`,
//!    `e = (q - q_ref) * 0.5`, result `p_local + n_ref * exp(-e)` (not finite:
//!    `Error::NoValue`).
//! 2. `trials_factor`: the value of step 1 (with its checks) divided by `p_local`; when
//!    `p_local` is below `T::MIN_POSITIVE`: `Error::NoValue`; not finite: `Error::NoValue`.
//! 3. `sidak_p_global`: `-exp_m1(trials * ln_1p(-p_local))` (the textbook form
//!    `1 - (1 - p)^N` loses all digits for `p = 1e-12`).
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, `args` = the inputs in the
//! order of the signature (`c.arg(i)`); result vector `[value]`.
