# Copyright 2026 Kevin J. Rice
"""Select number types while keeping the established backend and public signatures."""

import inspect
import math
import sys
from collections.abc import Callable, Iterable
from fractions import Fraction
from functools import wraps
from typing import Any, SupportsFloat, TypeGuard

_F32_MAX = float.fromhex("0x1.fffffep+127")


def _is_float32(value: object) -> TypeGuard[SupportsFloat]:
    """Recognize the caller's loaded numpy type without importing numpy."""
    numpy = sys.modules.get("numpy")
    scalar = getattr(numpy, "float32", None)
    return scalar is not None and isinstance(value, scalar)


def _checked(value: object, *, single: bool) -> object:
    """Convert exact inputs once and reject integers that binary64 cannot hold."""
    if isinstance(value, bool):
        message = "bool is not a real-number input"
        raise TypeError(message)
    if isinstance(value, (int, Fraction)):
        try:
            rounded = float(value)
        except OverflowError as error:
            message = "integer cannot be represented exactly as float"
            raise ValueError(message) from error
        integral = isinstance(value, int) or value.denominator == 1
        if integral and (not math.isfinite(rounded) or int(rounded) != value):
            message = "integer cannot be represented exactly as float"
            raise ValueError(message)
        value = rounded
    if _is_float32(value):
        value = float(value)
    if single and isinstance(value, float) and math.isfinite(value) and abs(value) > _F32_MAX:
        message = "value is above the range of f32"
        raise ValueError(message)
    return value


def _wrapper(
    plain: Callable[..., Any],
    narrow: Callable[..., Any],
    kinds: tuple[str, ...],
    *,
    force_single: bool,
) -> Callable[..., Any]:
    """Build one signature-preserving type selector for scalar or existing list inputs."""
    signature = inspect.signature(plain)

    @wraps(plain)
    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        items = list(bound.arguments.items())
        values = []
        for index, (key, value) in enumerate(items):
            kind = kinds[index] if index < len(kinds) else "same"
            if kind == "real":
                values.append(value)
            elif kind == "list":
                values.extend(value)
            elif key == "rest":
                values.extend(value[1:])
        single = force_single or (bool(values) and all(_is_float32(v) for v in values))
        for index, (key, value) in enumerate(items):
            kind = kinds[index] if index < len(kinds) else "same"
            if kind == "real":
                bound.arguments[key] = _checked(value, single=single)
            elif kind == "list":
                bound.arguments[key] = [_checked(v, single=single) for v in value]
            elif kind == "whole" and isinstance(value, bool):
                message = "bool is not a count input"
                raise TypeError(message)
            elif key == "rest":
                # The existing ctypes ratio API puts method and optional real priors in *rest.
                bound.arguments[key] = tuple(
                    _checked(v, single=single) if i else v for i, v in enumerate(value)
                )
        return (narrow if single else plain)(*bound.args, **bound.kwargs)

    return invoke


def _install(namespace: dict[str, Any], definitions: Iterable[tuple[Any, ...]]) -> None:
    """Wrap only forms present in the shared index, retaining all established exports."""
    for name, kinds, f32, _ratio, _integer in definitions:
        if name not in namespace:
            continue
        plain = namespace[name]
        narrow = namespace.get(name + "_f32", plain)
        namespace[name] = _wrapper(plain, narrow, kinds, force_single=False)
        if f32 != "-" and name + "_f32" in namespace:
            namespace[name + "_f32"] = _wrapper(narrow, narrow, kinds, force_single=True)
