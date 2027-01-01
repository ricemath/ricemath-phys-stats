# Copyright 2026 Kevin J. Rice
from fractions import Fraction
from typing import Protocol, TypeAlias, overload

from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import PhysStatsError as PhysStatsError
from ._errors import UnknownError as UnknownError
from ._missing import LibraryNotFoundError as LibraryNotFoundError
from ._number_extra import beta_cdf as beta_cdf
from ._number_extra import beta_cdf_f32 as beta_cdf_f32
from ._number_extra import beta_quantile as beta_quantile
from ._number_extra import beta_quantile_f32 as beta_quantile_f32
from ._number_extra import cash as cash
from ._number_extra import cash_f32 as cash_f32
from ._number_extra import count_ratio_interval as count_ratio_interval
from ._number_extra import count_ratio_interval_f32 as count_ratio_interval_f32
from ._number_extra import cstat as cstat
from ._number_extra import cstat_expected as cstat_expected
from ._number_extra import cstat_expected_f32 as cstat_expected_f32
from ._number_extra import cstat_f32 as cstat_f32
from ._number_extra import fraction_interval_bayes as fraction_interval_bayes
from ._number_extra import fraction_interval_bayes_f32 as fraction_interval_bayes_f32
from ._number_extra import fraction_interval_exact as fraction_interval_exact
from ._number_extra import fraction_interval_exact_f32 as fraction_interval_exact_f32
from ._number_extra import fraction_interval_wilson as fraction_interval_wilson
from ._number_extra import fraction_interval_wilson_f32 as fraction_interval_wilson_f32
from ._number_extra import fraction_median_bayes as fraction_median_bayes
from ._number_extra import fraction_median_bayes_f32 as fraction_median_bayes_f32
from ._number_extra import hardness_ratio_interval as hardness_ratio_interval
from ._number_extra import hardness_ratio_interval_f32 as hardness_ratio_interval_f32
from ._number_extra import wstat as wstat
from ._number_extra import wstat_f32 as wstat_f32
from ._uncertain import NearLimitWarning as NearLimitWarning

class _Float32(Protocol):
    def __float__(self) -> float: ...

_RealInput: TypeAlias = float | int | Fraction | _Float32

class Uncertain(Protocol):
    # An object with a numeric nominal value and standard deviation.
    nominal: float
    std_dev: float

# At run time the functions and exception classes come from ._native_pyo3 when it is
# importable, else from the ctypes layer; both have these names and signatures.

# The part-one names of the runtime list in __init__.py, sorted for the type checker.
__all__ = [
    "asimov_discovery_z",
    "asimov_discovery_z_f32",
    "asimov_discovery_z_unc",
    "asimov_discovery_z_unc_f32",
    "asimov_exclusion_z",
    "asimov_exclusion_z_f32",
    "cls_from_q",
    "cls_from_q_f32",
    "expected_cls_limit",
    "expected_cls_limit_f32",
    "gross_vitells_p_global",
    "gross_vitells_p_global_f32",
    "li_ma_z",
    "li_ma_z_f32",
    "normal_cdf",
    "normal_cdf_f32",
    "normal_sf",
    "normal_sf_f32",
    "onoff_profile_b",
    "onoff_profile_b_f32",
    "onoff_q",
    "onoff_q_f32",
    "p_value_from_q",
    "p_value_from_q_f32",
    "p_value_q_tilde",
    "p_value_q_tilde_f32",
    "sidak_p_global",
    "sidak_p_global_f32",
    "trials_factor",
    "trials_factor_f32",
    "z_from_p",
    "z_from_p_f32",
]
PART_TWO: list[str]
__version__: str

@overload
def asimov_discovery_z(s: _RealInput, b: _RealInput) -> float: ...
@overload
def asimov_discovery_z(
    s: _RealInput | Uncertain,
    b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def asimov_discovery_z_f32(s: _RealInput, b: _RealInput) -> float: ...
@overload
def asimov_discovery_z_f32(
    s: _RealInput | Uncertain,
    b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def asimov_discovery_z_unc(s: _RealInput, b: _RealInput, sigma_b: _RealInput) -> float: ...
@overload
def asimov_discovery_z_unc(
    s: _RealInput | Uncertain,
    b: _RealInput | Uncertain,
    sigma_b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def asimov_discovery_z_unc_f32(s: _RealInput, b: _RealInput, sigma_b: _RealInput) -> float: ...
@overload
def asimov_discovery_z_unc_f32(
    s: _RealInput | Uncertain,
    b: _RealInput | Uncertain,
    sigma_b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def asimov_exclusion_z(s: _RealInput, b: _RealInput) -> float: ...
@overload
def asimov_exclusion_z(
    s: _RealInput | Uncertain,
    b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def asimov_exclusion_z_f32(s: _RealInput, b: _RealInput) -> float: ...
@overload
def asimov_exclusion_z_f32(
    s: _RealInput | Uncertain,
    b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def normal_sf(z: _RealInput) -> float: ...
@overload
def normal_sf(z: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def normal_sf_f32(z: _RealInput) -> float: ...
@overload
def normal_sf_f32(z: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def normal_cdf(z: _RealInput) -> float: ...
@overload
def normal_cdf(z: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def normal_cdf_f32(z: _RealInput) -> float: ...
@overload
def normal_cdf_f32(z: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def z_from_p(p: _RealInput) -> float: ...
@overload
def z_from_p(p: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def z_from_p_f32(p: _RealInput) -> float: ...
@overload
def z_from_p_f32(p: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def p_value_from_q(q: _RealInput) -> tuple[float, float]: ...
@overload
def p_value_from_q(q: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def p_value_from_q_f32(q: _RealInput) -> tuple[float, float]: ...
@overload
def p_value_from_q_f32(q: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def p_value_q_tilde(q: _RealInput, mu_over_sigma: _RealInput) -> tuple[float, float]: ...
@overload
def p_value_q_tilde(
    q: _RealInput | Uncertain,
    mu_over_sigma: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def p_value_q_tilde_f32(q: _RealInput, mu_over_sigma: _RealInput) -> tuple[float, float]: ...
@overload
def p_value_q_tilde_f32(
    q: _RealInput | Uncertain,
    mu_over_sigma: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_from_q(q: _RealInput, q_asimov: _RealInput) -> float: ...
@overload
def cls_from_q(
    q: _RealInput | Uncertain,
    q_asimov: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_from_q_f32(q: _RealInput, q_asimov: _RealInput) -> float: ...
@overload
def cls_from_q_f32(
    q: _RealInput | Uncertain,
    q_asimov: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def expected_cls_limit(sigma: _RealInput, cl: _RealInput, n_sigma: _RealInput) -> float: ...
@overload
def expected_cls_limit(
    sigma: _RealInput | Uncertain,
    cl: _RealInput | Uncertain,
    n_sigma: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def expected_cls_limit_f32(sigma: _RealInput, cl: _RealInput, n_sigma: _RealInput) -> float: ...
@overload
def expected_cls_limit_f32(
    sigma: _RealInput | Uncertain,
    cl: _RealInput | Uncertain,
    n_sigma: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def gross_vitells_p_global(q: _RealInput, n_ref: _RealInput, q_ref: _RealInput) -> float: ...
@overload
def gross_vitells_p_global(
    q: _RealInput | Uncertain,
    n_ref: _RealInput | Uncertain,
    q_ref: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def gross_vitells_p_global_f32(q: _RealInput, n_ref: _RealInput, q_ref: _RealInput) -> float: ...
@overload
def gross_vitells_p_global_f32(
    q: _RealInput | Uncertain,
    n_ref: _RealInput | Uncertain,
    q_ref: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def trials_factor(q: _RealInput, n_ref: _RealInput, q_ref: _RealInput) -> float: ...
@overload
def trials_factor(
    q: _RealInput | Uncertain,
    n_ref: _RealInput | Uncertain,
    q_ref: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def trials_factor_f32(q: _RealInput, n_ref: _RealInput, q_ref: _RealInput) -> float: ...
@overload
def trials_factor_f32(
    q: _RealInput | Uncertain,
    n_ref: _RealInput | Uncertain,
    q_ref: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def sidak_p_global(p_local: _RealInput, trials: _RealInput) -> float: ...
@overload
def sidak_p_global(
    p_local: _RealInput | Uncertain,
    trials: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def sidak_p_global_f32(p_local: _RealInput, trials: _RealInput) -> float: ...
@overload
def sidak_p_global_f32(
    p_local: _RealInput | Uncertain,
    trials: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def li_ma_z(n_on: int, n_off: int, alpha: _RealInput) -> float: ...
@overload
def li_ma_z(
    n_on: int,
    n_off: int,
    alpha: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def li_ma_z_f32(n_on: int, n_off: int, alpha: _RealInput) -> float: ...
@overload
def li_ma_z_f32(
    n_on: int,
    n_off: int,
    alpha: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def onoff_profile_b(n_on: int, n_off: int, tau: _RealInput, s: _RealInput) -> float: ...
@overload
def onoff_profile_b(
    n_on: int,
    n_off: int,
    tau: _RealInput | Uncertain,
    s: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def onoff_profile_b_f32(n_on: int, n_off: int, tau: _RealInput, s: _RealInput) -> float: ...
@overload
def onoff_profile_b_f32(
    n_on: int,
    n_off: int,
    tau: _RealInput | Uncertain,
    s: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def onoff_q(n_on: int, n_off: int, tau: _RealInput, s: _RealInput) -> float: ...
@overload
def onoff_q(
    n_on: int,
    n_off: int,
    tau: _RealInput | Uncertain,
    s: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def onoff_q_f32(n_on: int, n_off: int, tau: _RealInput, s: _RealInput) -> float: ...
@overload
def onoff_q_f32(
    n_on: int,
    n_off: int,
    tau: _RealInput | Uncertain,
    s: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_pmf(n: int, mu: _RealInput) -> float: ...
@overload
def poisson_pmf(n: int, mu: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_pmf_f32(n: int, mu: _RealInput) -> float: ...
@overload
def poisson_pmf_f32(
    n: int,
    mu: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_cdf(n: int, mu: _RealInput) -> float: ...
@overload
def poisson_cdf(n: int, mu: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_cdf_f32(n: int, mu: _RealInput) -> float: ...
@overload
def poisson_cdf_f32(
    n: int,
    mu: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_sf(n: int, mu: _RealInput) -> float: ...
@overload
def poisson_sf(n: int, mu: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_sf_f32(n: int, mu: _RealInput) -> float: ...
@overload
def poisson_sf_f32(n: int, mu: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_values(n: int, s: _RealInput, b: _RealInput) -> tuple[float, ...]: ...
@overload
def cls_values(
    n: int,
    s: _RealInput | Uncertain,
    b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_values_f32(n: int, s: _RealInput, b: _RealInput) -> tuple[float, ...]: ...
@overload
def cls_values_f32(
    n: int,
    s: _RealInput | Uncertain,
    b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_upper_limit(n: int, b: _RealInput, cl: _RealInput) -> float: ...
@overload
def cls_upper_limit(
    n: int,
    b: _RealInput | Uncertain,
    cl: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_upper_limit_f32(n: int, b: _RealInput, cl: _RealInput) -> float: ...
@overload
def cls_upper_limit_f32(
    n: int,
    b: _RealInput | Uncertain,
    cl: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_expected_limits(b: _RealInput, cl: _RealInput) -> tuple[float, ...]: ...
@overload
def cls_expected_limits(
    b: _RealInput | Uncertain,
    cl: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_expected_limits_f32(b: _RealInput, cl: _RealInput) -> tuple[float, ...]: ...
@overload
def cls_expected_limits_f32(
    b: _RealInput | Uncertain,
    cl: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def discovery_p_value(n: int, b: _RealInput) -> tuple[float, float]: ...
@overload
def discovery_p_value(
    n: int,
    b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def discovery_p_value_f32(n: int, b: _RealInput) -> tuple[float, float]: ...
@overload
def discovery_p_value_f32(
    n: int,
    b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def lr_discovery_z(n: int, b: _RealInput) -> float: ...
@overload
def lr_discovery_z(n: int, b: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def lr_discovery_z_f32(n: int, b: _RealInput) -> float: ...
@overload
def lr_discovery_z_f32(
    n: int,
    b: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
def discovery_count(b: _RealInput, z: _RealInput) -> int: ...
def discovery_count_f32(b: _RealInput, z: _RealInput) -> int: ...
def fc_acceptance(mu: _RealInput, b: _RealInput, cl: _RealInput) -> tuple[float, ...]: ...
def fc_acceptance_f32(mu: _RealInput, b: _RealInput, cl: _RealInput) -> tuple[float, ...]: ...
@overload
def fc_interval(
    n: int,
    b: _RealInput,
    cl: _RealInput,
    step: _RealInput,
    mu_max: _RealInput,
) -> tuple[float, float]: ...
@overload
def fc_interval(
    n: int,
    b: _RealInput | Uncertain,
    cl: _RealInput | Uncertain,
    step: _RealInput | Uncertain,
    mu_max: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
def fc_interval_f32(
    n: int,
    b: _RealInput,
    cl: _RealInput,
    step: _RealInput,
    mu_max: _RealInput,
) -> tuple[float, float]: ...
@overload
def upper_limit(n: int, cl: _RealInput) -> float: ...
@overload
def upper_limit(n: int, cl: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def upper_limit_f32(n: int, cl: _RealInput) -> float: ...
@overload
def upper_limit_f32(
    n: int,
    cl: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def lower_limit(n: int, cl: _RealInput) -> float: ...
@overload
def lower_limit(n: int, cl: _RealInput | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def lower_limit_f32(n: int, cl: _RealInput) -> float: ...
@overload
def lower_limit_f32(
    n: int,
    cl: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def central_interval(n: int, cl: _RealInput) -> tuple[float, float]: ...
@overload
def central_interval(
    n: int,
    cl: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def central_interval_f32(n: int, cl: _RealInput) -> tuple[float, float]: ...
@overload
def central_interval_f32(
    n: int,
    cl: _RealInput | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
def onoff_p_bi(n_on: int, n_off: int, tau: _RealInput) -> float: ...
def onoff_p_bi_f32(n_on: int, n_off: int, tau: _RealInput) -> float: ...
def onoff_z_bi(n_on: int, n_off: int, tau: _RealInput) -> float: ...
def onoff_z_bi_f32(n_on: int, n_off: int, tau: _RealInput) -> float: ...
def fc_gauss_acceptance(m: _RealInput, cl: _RealInput) -> tuple[float, float]: ...
def fc_gauss_acceptance_f32(m: _RealInput, cl: _RealInput) -> tuple[float, float]: ...
def fc_gauss_interval(x: _RealInput, cl: _RealInput) -> tuple[float, float]: ...
def fc_gauss_interval_f32(x: _RealInput, cl: _RealInput) -> tuple[float, float]: ...
def fc_gauss_interval_sigma(
    x: _RealInput,
    sigma: _RealInput,
    cl: _RealInput,
) -> tuple[float, float]: ...
def fc_gauss_interval_sigma_f32(
    x: _RealInput,
    sigma: _RealInput,
    cl: _RealInput,
) -> tuple[float, float]: ...
