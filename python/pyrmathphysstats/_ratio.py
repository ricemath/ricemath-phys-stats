# Copyright 2026 Kevin J. Rice
"""Limits of the ratio of two counts and of the hardness ratio, over the C functions."""

import ctypes as c
from collections.abc import Callable
from typing import NamedTuple

from ._errors import check
from ._fraction_cash import _uint
from ._native import LIB, ErrorDetail

ABSENT_LIMIT = 6  # RM_PHYSSTATS_ABSENT_LIMIT of the C header
METHODS = {"exact": 0, "wilson": 1, "bayes": 2}
LAST_METHOD = 2
PRIOR_COUNT = 2


class RatioInterval(NamedTuple):
    """Limits of a ratio; `high` is None and `kind` is "absent_limit" when no upper limit exists."""

    low: float
    high: float | None
    kind: str


def _method(method: "int | str") -> int:
    """Return the C method code of a name or a code."""
    if isinstance(method, str) and method in METHODS:
        return METHODS[method]
    if isinstance(method, int) and not isinstance(method, bool) and 0 <= method <= LAST_METHOD:
        return method
    message = "method must be 0 (exact), 1 (wilson), 2 (bayes) or its name"
    raise ValueError(message)


def _build(
    prefix: str,
    suffix: str,
    real: type[c.c_double] | type[c.c_float],
) -> Callable[..., RatioInterval]:
    """Build one limit function of one precision."""
    native = getattr(LIB, f"rm_physstats_{prefix}_ratio_interval{suffix}")
    signature = [c.c_uint32] * 2 + [real] * 3 + [c.c_uint32] + [real] * 2
    signature += [c.POINTER(real * 2), c.POINTER(ErrorDetail)]
    for attribute, value in (("argtypes", signature), ("restype", c.c_int32)):
        setattr(native, attribute, value)

    def limits(
        first: int,
        second: int,
        exposure_first: float,
        exposure_second: float,
        cl: float,
        *rest: "int | str | float",
    ) -> RatioInterval:
        """Limits of the ratio; the upper limit is None when it does not exist.

        `rest` is `method` (default "exact"), then `prior_a` and `prior_b` (default 0.5 each).
        """
        method = rest[0] if rest else "exact"
        prior_a, prior_b = (
            (float(v) for v in rest[1:]) if len(rest) == PRIOR_COUNT + 1 else (0.5, 0.5)
        )
        if len(rest) not in (0, 1, PRIOR_COUNT + 1):
            message = "expected method, then prior_a and prior_b"
            raise TypeError(message)
        out, detail = (real * 2)(), ErrorDetail()
        args = (_uint("first", first), _uint("second", second), exposure_first, exposure_second)
        code = native(*args, cl, _method(method), prior_a, prior_b, c.byref(out), c.byref(detail))
        if code & 255 == ABSENT_LIMIT:
            return RatioInterval(float(out[0]), None, "absent_limit")
        check(code, detail)
        return RatioInterval(float(out[0]), float(out[1]), "ok")

    return limits


RATIO: dict[str, Callable[..., RatioInterval]] = {}
for _suffix, _real in (("", c.c_double), ("_f32", c.c_float)):
    RATIO["count_ratio_interval" + _suffix] = _build("count", _suffix, _real)
    RATIO["hardness_ratio_interval" + _suffix] = _build("hardness", _suffix, _real)
