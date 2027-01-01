//! Statistics of counting experiments in physics, for `f32` and `f64`.
//!
//! Poisson probabilities with stable forms and Gaussian tails; Asimov
//! significances with and without a background uncertainty; the p-value and the
//! significance of an observed count over a known background; classical Poisson limits;
//! the `CLs` method; Feldman-Cousins intervals for a Poisson count with background; the
//! profile likelihood of the on/off problem (Li-Ma); the asymptotic p-values of
//! profile-likelihood test statistics; and the look-elsewhere effect (Gross-Vitells, Sidak).
//! Scalar functions return a value or an [`Error`]. They are generic over the sealed
//! trait [`Float`]; counts are `u32` up to [`MAX_COUNT`].
//! The [`batch`] module accepts slices and reports length errors with [`BatchError`].
//!
//! Functions are available at the crate root and through their module paths,
//! for example `ricemath_phys_stats::poisson_sf` or `ricemath_phys_stats::poisson::poisson_sf`.
//!
//! Conventions: a p-value `p` and a significance `Z` are linked one-sided,
//! `p = 1 - Phi(Z)`; a confidence level `cl` is a number in `(0, 1)`, for example `0.9`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//! The crate has two dependencies: `libm`, and `ricemath-core`, which supplies the shared
//! measured-value types (`Measured`, `Uncertain`, `Fraction`) used by the `_u` functions.
//!
//! ```
//! use ricemath_phys_stats::{poisson_sf, z_from_p};
//! // 10 events seen over a known background of 3.2: the p-value and its significance.
//! let p = poisson_sf(10, 3.2_f64).unwrap();
//! let z = z_from_p(p).unwrap();
//! assert!((p - 1.762e-3).abs() < 1e-6);
//! assert!((z - 2.918).abs() < 1e-3);
//! ```
//! Given the crate, these functions can be imported at its root:
//!
//! ```
//! use ricemath_phys_stats::{
//!     asimov_discovery_z,
//!     asimov_discovery_z_unc,
//!     asimov_exclusion_z,
//!     discovery_p_value,
//!     lr_discovery_z,
//!     discovery_count,
//!     cls_values,
//!     cls_upper_limit,
//!     cls_expected_limits,
//!     fc_acceptance,
//!     fc_interval,
//!     p_value_from_q,
//!     p_value_q_tilde,
//!     cls_from_q,
//!     expected_cls_limit,
//!     li_ma_z,
//!     onoff_profile_b,
//!     onoff_q,
//!     gross_vitells_p_global,
//!     trials_factor,
//!     sidak_p_global,
//! };
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod error;
mod float;
mod number;
mod numeric_slope;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
mod solve;

pub mod asimov;
pub mod asymptotic;
pub mod batch;
pub mod beta;
pub mod cash;
pub mod cls;
pub mod count_ratio;
pub mod counting;
pub mod fc_gauss;
pub mod fc_poisson;
pub mod fraction;
pub mod lee;
pub mod limits;
pub mod normal;
pub mod onoff;
pub mod poisson;
pub mod uncertain;
#[path = "generated/uncertain_rest.rs"]
pub mod uncertain_rest;

pub use error::{Error, MAX_COUNT, MAX_MEAN};
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of every public function.
pub use asimov::{asimov_discovery_z, asimov_discovery_z_unc, asimov_exclusion_z};
pub use asymptotic::{cls_from_q, expected_cls_limit, p_value_from_q, p_value_q_tilde};
pub use batch::BatchError;
pub use batch::batch_kernel;
pub use batch::onoff_profile_b_batch;
pub use batch::onoff_profile_b_batch_ratio;
pub use beta::{beta_cdf, beta_quantile};
pub use cash::{cash, cstat, cstat_expected, wstat};
pub use cls::{cls_expected_limits, cls_upper_limit, cls_values};
pub use count_ratio::RatioMethod;
pub use count_ratio::{count_ratio_interval, hardness_ratio_interval};
pub use counting::{discovery_count, discovery_p_value, lr_discovery_z};
pub use fc_gauss::{fc_gauss_acceptance, fc_gauss_interval, fc_gauss_interval_sigma};
pub use fc_poisson::{fc_acceptance, fc_interval};
pub use fraction::{fraction_interval_bayes, fraction_interval_exact};
pub use fraction::{fraction_interval_wilson, fraction_median_bayes};
pub use lee::{gross_vitells_p_global, sidak_p_global, trials_factor};
pub use limits::{central_interval, lower_limit, upper_limit};
pub use normal::{normal_cdf, normal_sf, z_from_p};
pub use onoff::{li_ma_z, onoff_p_bi, onoff_profile_b, onoff_q, onoff_z_bi};
pub use poisson::{poisson_cdf, poisson_pmf, poisson_sf};
pub use uncertain_rest::{
    beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_sigma_u,
    fc_gauss_interval_u, fraction_interval_bayes_u, fraction_interval_exact_u,
    fraction_interval_wilson_u, fraction_median_bayes_u, onoff_p_bi_u, onoff_z_bi_u,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use asimov::{
    asimov_discovery_z_ratio, asimov_discovery_z_unc_ratio, asimov_exclusion_z_ratio,
};

pub use beta::{beta_cdf_ratio, beta_quantile_ratio};

pub use cash::{cash_ratio, cstat_expected_ratio, cstat_ratio, wstat_ratio};

pub use fraction::{
    fraction_interval_bayes_ratio, fraction_interval_exact_ratio, fraction_interval_wilson_ratio,
    fraction_median_bayes_ratio,
};

pub use lee::{gross_vitells_p_global_ratio, sidak_p_global_ratio, trials_factor_ratio};

pub use fc_gauss::{
    fc_gauss_acceptance_ratio, fc_gauss_interval_ratio, fc_gauss_interval_sigma_ratio,
};

pub use asymptotic::{
    cls_from_q_ratio, expected_cls_limit_ratio, p_value_from_q_ratio, p_value_q_tilde_ratio,
};

pub use counting::{discovery_count_ratio, discovery_p_value_ratio, lr_discovery_z_ratio};

pub use normal::{normal_cdf_ratio, normal_sf_ratio, z_from_p_ratio};

pub use fc_poisson::{fc_acceptance_ratio, fc_interval_ratio};

pub use count_ratio::{count_ratio_interval_ratio, hardness_ratio_interval_ratio};

pub use cls::{cls_expected_limits_ratio, cls_upper_limit_ratio, cls_values_ratio};

pub use onoff::{
    li_ma_z_ratio, onoff_p_bi_ratio, onoff_profile_b_ratio, onoff_q_ratio, onoff_z_bi_ratio,
};

pub use poisson::{poisson_cdf_ratio, poisson_pmf_ratio, poisson_sf_ratio};

pub use limits::{central_interval_ratio, lower_limit_ratio, upper_limit_ratio};

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
