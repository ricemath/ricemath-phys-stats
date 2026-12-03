# Copyright 2026 Kevin J. Rice
"""Physics counting statistics through the checkout's C library (Python 3.10+)."""

from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import PhysStatsError as PhysStatsError
from ._errors import UnknownError as UnknownError
from ._functions import FUNCTIONS
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__all__ = [
    "asimov_discovery_z",
    "asimov_discovery_z_f32",
    "asimov_discovery_z_unc",
    "asimov_discovery_z_unc_f32",
    "asimov_exclusion_z",
    "asimov_exclusion_z_f32",
    "normal_sf",
    "normal_sf_f32",
    "normal_cdf",
    "normal_cdf_f32",
    "z_from_p",
    "z_from_p_f32",
    "p_value_from_q",
    "p_value_from_q_f32",
    "p_value_q_tilde",
    "p_value_q_tilde_f32",
    "cls_from_q",
    "cls_from_q_f32",
    "expected_cls_limit",
    "expected_cls_limit_f32",
    "gross_vitells_p_global",
    "gross_vitells_p_global_f32",
    "trials_factor",
    "trials_factor_f32",
    "sidak_p_global",
    "sidak_p_global_f32",
    "li_ma_z",
    "li_ma_z_f32",
    "onoff_profile_b",
    "onoff_profile_b_f32",
    "onoff_q",
    "onoff_q_f32",
]
globals().update(FUNCTIONS)
__version__ = LIB.rm_physstats_version().decode()
