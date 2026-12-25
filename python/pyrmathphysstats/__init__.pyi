# Copyright 2026 Kevin J. Rice
from typing import Protocol, overload

from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import PhysStatsError as PhysStatsError
from ._errors import UnknownError as UnknownError
from ._missing import LibraryNotFoundError as LibraryNotFoundError
from ._uncertain import NearLimitWarning as NearLimitWarning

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
def asimov_discovery_z(s: float, b: float) -> float: ...
@overload
def asimov_discovery_z(
    s: float | Uncertain,
    b: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def asimov_discovery_z_f32(s: float, b: float) -> float: ...
@overload
def asimov_discovery_z_f32(
    s: float | Uncertain,
    b: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def asimov_discovery_z_unc(s: float, b: float, sigma_b: float) -> float: ...
@overload
def asimov_discovery_z_unc(
    s: float | Uncertain,
    b: float | Uncertain,
    sigma_b: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def asimov_discovery_z_unc_f32(s: float, b: float, sigma_b: float) -> float: ...
@overload
def asimov_discovery_z_unc_f32(
    s: float | Uncertain,
    b: float | Uncertain,
    sigma_b: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def asimov_exclusion_z(s: float, b: float) -> float: ...
@overload
def asimov_exclusion_z(
    s: float | Uncertain,
    b: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def asimov_exclusion_z_f32(s: float, b: float) -> float: ...
@overload
def asimov_exclusion_z_f32(
    s: float | Uncertain,
    b: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def normal_sf(z: float) -> float: ...
@overload
def normal_sf(z: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def normal_sf_f32(z: float) -> float: ...
@overload
def normal_sf_f32(z: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def normal_cdf(z: float) -> float: ...
@overload
def normal_cdf(z: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def normal_cdf_f32(z: float) -> float: ...
@overload
def normal_cdf_f32(z: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def z_from_p(p: float) -> float: ...
@overload
def z_from_p(p: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def z_from_p_f32(p: float) -> float: ...
@overload
def z_from_p_f32(p: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def p_value_from_q(q: float) -> tuple[float, float]: ...
@overload
def p_value_from_q(q: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def p_value_from_q_f32(q: float) -> tuple[float, float]: ...
@overload
def p_value_from_q_f32(q: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def p_value_q_tilde(q: float, mu_over_sigma: float) -> tuple[float, float]: ...
@overload
def p_value_q_tilde(
    q: float | Uncertain,
    mu_over_sigma: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def p_value_q_tilde_f32(q: float, mu_over_sigma: float) -> tuple[float, float]: ...
@overload
def p_value_q_tilde_f32(
    q: float | Uncertain,
    mu_over_sigma: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_from_q(q: float, q_asimov: float) -> float: ...
@overload
def cls_from_q(
    q: float | Uncertain,
    q_asimov: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_from_q_f32(q: float, q_asimov: float) -> float: ...
@overload
def cls_from_q_f32(
    q: float | Uncertain,
    q_asimov: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def expected_cls_limit(sigma: float, cl: float, n_sigma: float) -> float: ...
@overload
def expected_cls_limit(
    sigma: float | Uncertain,
    cl: float | Uncertain,
    n_sigma: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def expected_cls_limit_f32(sigma: float, cl: float, n_sigma: float) -> float: ...
@overload
def expected_cls_limit_f32(
    sigma: float | Uncertain,
    cl: float | Uncertain,
    n_sigma: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def gross_vitells_p_global(q: float, n_ref: float, q_ref: float) -> float: ...
@overload
def gross_vitells_p_global(
    q: float | Uncertain,
    n_ref: float | Uncertain,
    q_ref: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def gross_vitells_p_global_f32(q: float, n_ref: float, q_ref: float) -> float: ...
@overload
def gross_vitells_p_global_f32(
    q: float | Uncertain,
    n_ref: float | Uncertain,
    q_ref: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def trials_factor(q: float, n_ref: float, q_ref: float) -> float: ...
@overload
def trials_factor(
    q: float | Uncertain,
    n_ref: float | Uncertain,
    q_ref: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def trials_factor_f32(q: float, n_ref: float, q_ref: float) -> float: ...
@overload
def trials_factor_f32(
    q: float | Uncertain,
    n_ref: float | Uncertain,
    q_ref: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def sidak_p_global(p_local: float, trials: float) -> float: ...
@overload
def sidak_p_global(
    p_local: float | Uncertain,
    trials: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def sidak_p_global_f32(p_local: float, trials: float) -> float: ...
@overload
def sidak_p_global_f32(
    p_local: float | Uncertain,
    trials: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def li_ma_z(n_on: int, n_off: int, alpha: float) -> float: ...
@overload
def li_ma_z(
    n_on: int,
    n_off: int,
    alpha: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def li_ma_z_f32(n_on: int, n_off: int, alpha: float) -> float: ...
@overload
def li_ma_z_f32(
    n_on: int,
    n_off: int,
    alpha: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def onoff_profile_b(n_on: int, n_off: int, tau: float, s: float) -> float: ...
@overload
def onoff_profile_b(
    n_on: int,
    n_off: int,
    tau: float | Uncertain,
    s: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def onoff_profile_b_f32(n_on: int, n_off: int, tau: float, s: float) -> float: ...
@overload
def onoff_profile_b_f32(
    n_on: int,
    n_off: int,
    tau: float | Uncertain,
    s: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def onoff_q(n_on: int, n_off: int, tau: float, s: float) -> float: ...
@overload
def onoff_q(
    n_on: int,
    n_off: int,
    tau: float | Uncertain,
    s: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def onoff_q_f32(n_on: int, n_off: int, tau: float, s: float) -> float: ...
@overload
def onoff_q_f32(
    n_on: int,
    n_off: int,
    tau: float | Uncertain,
    s: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_pmf(n: int, mu: float) -> float: ...
@overload
def poisson_pmf(n: int, mu: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_pmf_f32(n: int, mu: float) -> float: ...
@overload
def poisson_pmf_f32(n: int, mu: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_cdf(n: int, mu: float) -> float: ...
@overload
def poisson_cdf(n: int, mu: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_cdf_f32(n: int, mu: float) -> float: ...
@overload
def poisson_cdf_f32(n: int, mu: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_sf(n: int, mu: float) -> float: ...
@overload
def poisson_sf(n: int, mu: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def poisson_sf_f32(n: int, mu: float) -> float: ...
@overload
def poisson_sf_f32(n: int, mu: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_values(n: int, s: float, b: float) -> tuple[float, ...]: ...
@overload
def cls_values(
    n: int,
    s: float | Uncertain,
    b: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_values_f32(n: int, s: float, b: float) -> tuple[float, ...]: ...
@overload
def cls_values_f32(
    n: int,
    s: float | Uncertain,
    b: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_upper_limit(n: int, b: float, cl: float) -> float: ...
@overload
def cls_upper_limit(
    n: int,
    b: float | Uncertain,
    cl: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_upper_limit_f32(n: int, b: float, cl: float) -> float: ...
@overload
def cls_upper_limit_f32(
    n: int,
    b: float | Uncertain,
    cl: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_expected_limits(b: float, cl: float) -> tuple[float, ...]: ...
@overload
def cls_expected_limits(
    b: float | Uncertain,
    cl: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def cls_expected_limits_f32(b: float, cl: float) -> tuple[float, ...]: ...
@overload
def cls_expected_limits_f32(
    b: float | Uncertain,
    cl: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def discovery_p_value(n: int, b: float) -> tuple[float, float]: ...
@overload
def discovery_p_value(n: int, b: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def discovery_p_value_f32(n: int, b: float) -> tuple[float, float]: ...
@overload
def discovery_p_value_f32(
    n: int,
    b: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
@overload
def lr_discovery_z(n: int, b: float) -> float: ...
@overload
def lr_discovery_z(n: int, b: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def lr_discovery_z_f32(n: int, b: float) -> float: ...
@overload
def lr_discovery_z_f32(n: int, b: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
def discovery_count(b: float, z: float) -> int: ...
def discovery_count_f32(b: float, z: float) -> int: ...
def fc_acceptance(mu: float, b: float, cl: float) -> tuple[float, ...]: ...
def fc_acceptance_f32(mu: float, b: float, cl: float) -> tuple[float, ...]: ...
@overload
def fc_interval(n: int, b: float, cl: float, step: float, mu_max: float) -> tuple[float, float]: ...
@overload
def fc_interval(
    n: int,
    b: float | Uncertain,
    cl: float | Uncertain,
    step: float | Uncertain,
    mu_max: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
def fc_interval_f32(
    n: int,
    b: float,
    cl: float,
    step: float,
    mu_max: float,
) -> tuple[float, float]: ...
@overload
def upper_limit(n: int, cl: float) -> float: ...
@overload
def upper_limit(n: int, cl: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def upper_limit_f32(n: int, cl: float) -> float: ...
@overload
def upper_limit_f32(n: int, cl: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def lower_limit(n: int, cl: float) -> float: ...
@overload
def lower_limit(n: int, cl: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def lower_limit_f32(n: int, cl: float) -> float: ...
@overload
def lower_limit_f32(n: int, cl: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def central_interval(n: int, cl: float) -> tuple[float, float]: ...
@overload
def central_interval(n: int, cl: float | Uncertain) -> float | tuple[float, ...] | Uncertain: ...
@overload
def central_interval_f32(n: int, cl: float) -> tuple[float, float]: ...
@overload
def central_interval_f32(
    n: int,
    cl: float | Uncertain,
) -> float | tuple[float, ...] | Uncertain: ...
def onoff_p_bi(n_on: int, n_off: int, tau: float) -> float: ...
def onoff_p_bi_f32(n_on: int, n_off: int, tau: float) -> float: ...
def onoff_z_bi(n_on: int, n_off: int, tau: float) -> float: ...
def onoff_z_bi_f32(n_on: int, n_off: int, tau: float) -> float: ...
def fc_gauss_acceptance(m: float, cl: float) -> tuple[float, float]: ...
def fc_gauss_acceptance_f32(m: float, cl: float) -> tuple[float, float]: ...
def fc_gauss_interval(x: float, cl: float) -> tuple[float, float]: ...
def fc_gauss_interval_f32(x: float, cl: float) -> tuple[float, float]: ...
def fc_gauss_interval_sigma(x: float, sigma: float, cl: float) -> tuple[float, float]: ...
def fc_gauss_interval_sigma_f32(x: float, sigma: float, cl: float) -> tuple[float, float]: ...
