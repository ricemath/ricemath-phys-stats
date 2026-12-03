# Copyright 2026 Kevin J. Rice
"""Generate the part-one Python functions from the ABI table."""

import ctypes as c
import inspect
from collections.abc import Callable

from ._errors import check
from ._native import FUNCTIONS as ABI_FUNCTIONS
from ._native import LIB, ErrorDetail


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

    invoke.__name__ = name
    invoke.__doc__ = f"Call {name} through the C ABI; raise PhysStatsError on failure."
    invoke.__signature__ = signature
    return invoke


FUNCTIONS = {
    name + suffix: factory(name + suffix, params)
    for name, params, _ in ABI_FUNCTIONS[:16]
    for suffix in ("", "_f32")
}
