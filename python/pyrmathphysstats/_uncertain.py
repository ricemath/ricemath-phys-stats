# Copyright 2026 Kevin J. Rice
"""Uncertain scalar inputs: the fallback taken only after the numeric path rejects an argument."""

import ctypes as c
import importlib
import math
import warnings
from collections.abc import Callable, Mapping, Sequence

COUNTS = {"n", "n_on", "n_off"}
NOTE_NEAR_LIMIT = 1
NOTE_UNAVAILABLE = 2
BAD_STD_DEV = 6
BAD_CORRELATION = 7
UNAVAILABLE = 8
KIND_MASK = 255
FIRST_NEW_KIND = 6


class NearLimitWarning(UserWarning):
    """An input's two-standard-deviation interval leaves its range or reaches a corner."""


class UncertainResult(Sequence):  # type: ignore[type-arg]
    """Several outputs; `unavailable` maps an output index to the reason of a None field."""

    def __init__(self, fields: list[object], unavailable: dict[int, str]) -> None:
        """Keep the output fields and the reasons of the lost ones."""
        self._fields = tuple(fields)
        self.unavailable = unavailable

    def __len__(self) -> int:
        """Return the number of outputs."""
        return len(self._fields)

    def __getitem__(self, index: int | slice) -> object:
        """Return one output, or a tuple for a slice."""
        return self._fields[index]


def _structs(real: type) -> tuple[type, type]:
    class Out(c.Structure):
        _fields_ = [("value", real), ("std_dev", real), ("note", c.c_int32)]

    return Out, real


def _covariance() -> Callable[[object, object], float] | None:
    """Look up the covariance function lazily; only the uncertain path ever calls this."""
    try:
        module = importlib.import_module("pyrmathuncertain")
    except ImportError:
        return None
    function = getattr(module, "covariance", None)
    return function if callable(function) else None


def _number(value: object, what: str) -> float:
    try:
        return float(value)  # type: ignore[arg-type]
    except (TypeError, ValueError) as error:
        message = f"{what} must be a real number"
        raise TypeError(message) from error


def _correlation(items: list[tuple[object, float, float]]) -> list[float] | None:
    """Row-major correlation of all real inputs from the covariance function, or None."""
    count = len(items)
    live = [i for i, (obj, _, sd) in enumerate(items) if obj is not None and sd > 0]
    covariance = _covariance() if len(live) > 1 else None
    if covariance is None:
        return None
    matrix = [1.0 if i == j else 0.0 for i in range(count) for j in range(count)]
    for a in live:
        for b in live:
            if a != b:
                ratio = _number(covariance(items[a][0], items[b][0]), "covariance")
                matrix[a * count + b] = ratio / (items[a][2] * items[b][2])
    return matrix


def _raise(errors: object, code: int, detail: object) -> None:
    """Map the three new C kinds onto the existing exception classes of `errors`."""
    kind = code & KIND_MASK
    if kind in {BAD_STD_DEV, BAD_CORRELATION}:
        raise errors.InvalidInputError(code, detail)
    if kind == UNAVAILABLE:
        raise errors.NoValueError(code, detail)
    errors.check(code, detail)
    raise errors.PhysStatsError(code, detail)


def _reject_batch(arguments: Mapping[str, object]) -> None:
    for name, value in arguments.items():
        if hasattr(value, "nominal") or isinstance(value, str | bytes):
            continue
        try:
            elements = list(value)
        except TypeError:
            continue
        if any(hasattr(e, "nominal") and hasattr(e, "std_dev") for e in elements):
            message = f"{name}: uncertain batch elements are not supported; pass scalars"
            raise TypeError(message)


def propagator(
    lib: c.CDLL,
    name: str,
    params: str,
    outputs: int,
    kinds: tuple[type, object],
) -> Callable[[Mapping[str, object], Exception], object] | None:
    """Build the fallback of one function, or None when the library has no such export."""
    f32 = name.endswith("_f32")
    symbol = "rm_phys_stats_" + name + "_propagate"
    native = getattr(lib, symbol, None)
    if native is None or outputs < 1:
        return None
    real = c.c_float if f32 else c.c_double
    out_type = _structs(real)[0]
    names = [p for p in params.split() if p not in COUNTS]
    counts = [p for p in params.split() if p in COUNTS]
    native.argtypes = [
        *[c.c_uint32] * len(counts),
        c.POINTER(real),
        c.POINTER(real),
        c.POINTER(real),
        c.POINTER(out_type),
        c.POINTER(real),
        c.POINTER(kinds[0]),
    ]
    native.restype = c.c_int32
    note_text = lib.rm_phys_stats_note_text
    note_text.argtypes = [c.c_int32]
    note_text.restype = c.c_char_p

    def run(arguments: Mapping[str, object], error: Exception) -> object:
        items: list[tuple[object, float, float]] = []
        for param in names:
            value = arguments[param]
            if hasattr(value, "nominal") and hasattr(value, "std_dev"):
                nominal = _number(value.nominal, f"{param}.nominal")
                deviation = _number(value.std_dev, f"{param}.std_dev")
                items.append((value, nominal, deviation))
            else:
                try:
                    items.append((None, float(value), 0.0))
                except (TypeError, ValueError):
                    _reject_batch(arguments)
                    raise error from None
        if all(obj is None for obj, _, _ in items):
            _reject_batch(arguments)
            raise error
        count = len(items)
        corr = _correlation(items)
        values = (real * count)(*[v for _, v, _ in items])
        devs = (real * count)(*[s for _, _, s in items])
        matrix = (real * (count * count))(*corr) if corr is not None else None
        out = (out_type * outputs)()
        grad = (real * (count * outputs))()
        detail = kinds[0]()
        status = native(
            *[arguments[p] for p in counts],
            values,
            devs,
            matrix,
            out,
            grad,
            c.byref(detail),
        )
        if status:
            _raise(kinds[1], status, detail)
        return _assemble(out, grad, items, names, note_text)

    return run


def _assemble(
    out: object,
    grad: object,
    items: list,
    names: list[str],
    note_text: Callable,
) -> object:
    count = len(items)
    fields: list[object] = []
    unavailable: dict[int, str] = {}
    warned: set[int] = set()
    for row, result in enumerate(out):
        kind = result.note & KIND_MASK
        if kind == NOTE_UNAVAILABLE:
            fields.append(None)
            unavailable[row] = note_text(result.note).decode()
            continue
        if kind == NOTE_NEAR_LIMIT:
            position = result.note >> 8
            if position not in warned and 1 <= position <= len(names):
                warned.add(position)
                text = (
                    f"{names[position - 1]}: the two-standard-deviation interval "
                    "leaves its range or reaches a corner; the result is complete"
                )
                warnings.warn(NearLimitWarning(text), stacklevel=4)
        total: object = result.value
        first = None
        added = False
        for index, (obj, _, deviation) in enumerate(items):
            if obj is None:
                continue
            first = first if first is not None else obj
            if deviation == 0 or not math.isfinite(grad[row * count + index]):
                continue
            total = total + grad[row * count + index] * (obj - obj.nominal)
            added = True
        if not added and first is not None:
            total = total + 0.0 * (first - first.nominal)
        fields.append(total)
    if len(fields) == 1:
        return fields[0]
    return UncertainResult(fields, unavailable)
