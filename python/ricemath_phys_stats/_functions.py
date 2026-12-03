# Copyright 2026 Kevin J. Rice
"""Generate the part-one Python functions from the ABI table."""

import ctypes as c
import inspect
from collections.abc import Callable

from ._errors import check
from ._native import FUNCTIONS, LIB, ErrorDetail


def factory(name: str, params: str) -> Callable[..., float | tuple[float, ...]]:
    """Bind Python arguments before allocating independent output and detail storage."""
    signature = inspect.Signature(
        [
            inspect.Parameter(
                p,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=int if p in {"n_on", "n_off"} else float,
            )
            for p in params.split()
        ],
        return_annotation=tuple[float, float] if name.startswith("p_value_") else float,
    )
    native = getattr(LIB, "rm_physstats_" + name)

    def invoke(*args: float, **kwargs: float) -> float | tuple[float, ...]:
        bound = signature.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        for param, value in bound.arguments.items():
            if param in {"n_on", "n_off"} and (
                not isinstance(value, int) or not 0 <= value < 2**32
            ):
                message = f"{param} must be a uint32 integer"
                raise ValueError(message)
        output, detail = native.argtypes[-2]._type_(), ErrorDetail()
        check(native(*values, c.byref(output), c.byref(detail)), detail)
        return tuple(output) if isinstance(output, c.Array) else output.value

    invoke.__name__, invoke.__doc__ = (
        name,
        f"Call {name} through the C ABI; raise PhysStatsError on failure.",
    )
    invoke.__signature__ = signature
    return invoke


FUNCTIONS = {
    name + suffix: factory(name + suffix, params)
    for name, params, _ in FUNCTIONS[:16]
    for suffix in ("", "_f32")
}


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


def __getattr__(name: str) -> Callable[..., float | tuple[float, ...]]:
    """Expose the generated callables for imports and static API discovery."""
    try:
        return FUNCTIONS[name]
    except KeyError as error:
        raise AttributeError(name) from error
