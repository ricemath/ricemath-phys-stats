# Copyright 2026 Kevin J. Rice
"""Fraction intervals, the beta function, and the Cash, C and W statistics through the C ABI."""

import ctypes as c
from collections.abc import Callable, Sequence
from typing import Any

from ._errors import check
from ._native import LIB, ErrorDetail

U32_LIMIT = 2**32
CType = Any  # a ctypes type object


def _uint(name: str, value: float) -> int:
    """Return an exact uint32 count, or raise the same ValueError as the other counts."""
    if isinstance(value, float) and value.is_integer():
        value = int(value)
    if not isinstance(value, int) or isinstance(value, bool) or not 0 <= value < U32_LIMIT:
        message = f"{name} must be a uint32 integer"
        raise ValueError(message)
    return value


def _prototype(name: str, args: list[CType], out: CType) -> Callable[..., int]:
    """Set the argument and result types of one native function and return it."""
    native = getattr(LIB, "rm_physstats_" + name)
    signature = [*args, c.POINTER(out), c.POINTER(ErrorDetail)]
    for attribute, value in (("argtypes", signature), ("restype", c.c_int32)):
        setattr(native, attribute, value)
    return native


def _run(native: Callable[..., int], out: CType, *args: object) -> object:
    """Call with fresh output and detail storage; raise PhysStatsError on failure."""
    result, detail = out(), ErrorDetail()
    check(native(*args, c.byref(result), c.byref(detail)), detail)
    return result


def _call(native: Callable[..., int], out: CType, *args: object) -> float:
    """Call a function with one real result."""
    result = _run(native, out, *args)
    if not isinstance(result, (c.c_double, c.c_float)):
        message = "the result is not a scalar"
        raise TypeError(message)
    return float(result.value)


def _call_pair(native: Callable[..., int], out: CType, *args: object) -> tuple[float, float]:
    """Call a function with a pair of real results."""
    result = _run(native, out, *args)
    if not isinstance(result, c.Array):
        message = "the result is not a pair"
        raise TypeError(message)
    return (float(result[0]), float(result[1]))


def _scalar_functions(suffix: str, real: CType) -> dict[str, Callable[..., Any]]:
    """Build the beta and fraction functions of one precision."""
    pair = real * 2
    beta_cdf = _prototype("beta_cdf" + suffix, [real] * 3, real)
    beta_quantile = _prototype("beta_quantile" + suffix, [real] * 3, real)
    bayes = _prototype("fraction_interval_bayes" + suffix, [c.c_uint32] * 2 + [real] * 3, pair)
    median = _prototype("fraction_median_bayes" + suffix, [c.c_uint32] * 2 + [real] * 2, real)
    exact = _prototype("fraction_interval_exact" + suffix, [c.c_uint32] * 2 + [real], pair)
    wilson = _prototype("fraction_interval_wilson" + suffix, [c.c_uint32] * 2 + [real], pair)

    def make_beta_cdf(x: float, a: float, b: float) -> float:
        """Regularized incomplete beta function I_x(a, b)."""
        return _call(beta_cdf, real, x, a, b)

    def make_beta_quantile(p: float, a: float, b: float) -> float:
        """Inverse of the regularized incomplete beta function."""
        return _call(beta_quantile, real, p, a, b)

    def fraction_interval_bayes(
        k: int,
        n: int,
        cl: float,
        prior_a: float = 1.0,
        prior_b: float = 1.0,
    ) -> tuple[float, float]:
        """Central Bayesian interval of a fraction; a uniform prior unless given."""
        return _call_pair(bayes, pair, _uint("k", k), _uint("n", n), cl, prior_a, prior_b)

    def fraction_median_bayes(k: int, n: int, prior_a: float = 1.0, prior_b: float = 1.0) -> float:
        """Median of the Bayesian posterior of a fraction."""
        return _call(median, real, _uint("k", k), _uint("n", n), prior_a, prior_b)

    def fraction_interval_exact(k: int, n: int, cl: float) -> tuple[float, float]:
        """Exact (Clopper-Pearson) interval of a fraction."""
        return _call_pair(exact, pair, _uint("k", k), _uint("n", n), cl)

    def fraction_interval_wilson(k: int, n: int, cl: float) -> tuple[float, float]:
        """Wilson score interval of a fraction."""
        return _call_pair(wilson, pair, _uint("k", k), _uint("n", n), cl)

    functions = {
        "beta_cdf": make_beta_cdf,
        "beta_quantile": make_beta_quantile,
        "fraction_interval_bayes": fraction_interval_bayes,
        "fraction_median_bayes": fraction_median_bayes,
        "fraction_interval_exact": fraction_interval_exact,
        "fraction_interval_wilson": fraction_interval_wilson,
    }
    return {name + suffix: function for name, function in functions.items()}


def _same_length(first: Sequence[object], second: Sequence[object]) -> None:
    """Refuse arrays of different lengths before any pointer reaches C."""
    if len(first) != len(second):
        message = "the arrays must have the same length"
        raise ValueError(message)


def _counts(name: str, values: Sequence[int]) -> object:
    """Copy counts into a uint32 array."""
    return (c.c_uint32 * len(values))(*(_uint(name, v) for v in values))


def _slice_functions(suffix: str, real: CType) -> dict[str, Callable[..., Any]]:
    """Build the Cash, C and W statistics of one precision."""
    pointer, count_pointer = c.POINTER(real), c.POINTER(c.c_uint32)
    sizes = [c.c_size_t]
    cash_native = _prototype("cash" + suffix, [count_pointer, pointer, *sizes], real)
    cstat_native = _prototype("cstat" + suffix, [count_pointer, pointer, *sizes], real)
    expected_native = _prototype("cstat_expected" + suffix, [pointer, *sizes], real * 2)
    wstat_native = _prototype(
        "wstat" + suffix,
        [count_pointer, count_pointer, pointer, c.c_size_t, real],
        real,
    )

    def cash(counts: Sequence[int], model: Sequence[float]) -> float:
        """Cash statistic of counts against a model."""
        _same_length(counts, model)
        return _call(
            cash_native,
            real,
            _counts("counts", counts),
            (real * len(model))(*model),
            len(counts),
        )

    def cstat(counts: Sequence[int], model: Sequence[float]) -> float:
        """C statistic (Cash minus the saturated term) of counts against a model."""
        _same_length(counts, model)
        return _call(
            cstat_native,
            real,
            _counts("counts", counts),
            (real * len(model))(*model),
            len(counts),
        )

    def cstat_expected(model: Sequence[float]) -> tuple[float, float]:
        """Give the expected value and standard deviation of the C statistic."""
        return _call_pair(expected_native, real * 2, (real * len(model))(*model), len(model))

    def wstat(
        on_counts: Sequence[int],
        off_counts: Sequence[int],
        tau: float,
        model_signal: Sequence[float],
    ) -> float:
        """W statistic of on/off counts with the on/off exposure ratio tau."""
        _same_length(on_counts, off_counts)
        _same_length(on_counts, model_signal)
        return _call(
            wstat_native,
            real,
            _counts("on_counts", on_counts),
            _counts("off_counts", off_counts),
            (real * len(model_signal))(*model_signal),
            len(on_counts),
            tau,
        )

    functions = {"cash": cash, "cstat": cstat, "cstat_expected": cstat_expected, "wstat": wstat}
    return {name + suffix: function for name, function in functions.items()}


FRACTION_CASH: dict[str, Callable[..., Any]] = {}
for _suffix, _real in (("", c.c_double), ("_f32", c.c_float)):
    FRACTION_CASH |= _scalar_functions(_suffix, _real) | _slice_functions(_suffix, _real)
