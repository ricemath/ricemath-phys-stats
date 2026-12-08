# Copyright 2026 Kevin J. Rice
"""Generate the part-one Python functions from the ABI table."""

import ctypes as c
import inspect
from collections.abc import Callable

from ._errors import check
from ._native import FUNCTIONS, LIB, ErrorDetail

PAIR = 2
COUNTS = {"n", "n_on", "n_off"}


def factory(
    name: str,
    params: str,
    returns: object = float,
) -> Callable[..., float | tuple[float, ...]]:
    """Bind Python arguments before allocating independent output and detail storage."""
    signature = inspect.Signature(
        [
            inspect.Parameter(
                p,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=int if p in COUNTS else float,
            )
            for p in params.split()
        ],
        return_annotation=returns,
    )
    native = getattr(LIB, "rm_physstats_" + name)

    def invoke(*args: float, **kwargs: float) -> float | tuple[float, ...]:
        bound = signature.bind(*args, **kwargs)
        for param in COUNTS & bound.arguments.keys():
            value = bound.arguments[param]
            if isinstance(value, float) and value.is_integer():
                value = bound.arguments[param] = int(value)
            if not isinstance(value, int) or not 0 <= value < 2**32:
                message = f"{param} must be a uint32 integer"
                raise ValueError(message)
        values = list(bound.arguments.values())
        output, detail = native.argtypes[-2]._type_(), ErrorDetail()
        check(native(*values, c.byref(output), c.byref(detail)), detail)
        return tuple(output) if isinstance(output, c.Array) else output.value

    invoke.__name__ = name
    invoke.__doc__ = f"Call {name} through the C ABI; raise PhysStatsError on failure."
    vars(invoke)["__signature__"] = signature
    return invoke


def result_type(width: int) -> object:
    """Return the Python result annotation for a table row."""
    if width == PAIR:
        return tuple[float, float]
    if width == 1:
        return float
    return int if width == -1 else tuple[float, ...]


WRAPPERS = {
    name + suffix: factory(name + suffix, params, result_type(width))
    for name, params, width in FUNCTIONS
    for suffix in ("", "_f32")
}
