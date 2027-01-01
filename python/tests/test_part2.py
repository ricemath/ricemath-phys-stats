# Copyright 2026 Kevin J. Rice
"""Given the C build, verify the part-two functions against native Rust results."""

import ctypes as c
import os
import struct
from itertools import chain
from pathlib import Path

import pyrmathphysstats as stats
import pytest
from pyrmathphysstats import _native
from pyrmathphysstats._functions import WRAPPERS

MODULES = {
    "poisson": ("poisson_pmf", "poisson_cdf", "poisson_sf"),
    "cls": ("cls_values", "cls_upper_limit", "cls_expected_limits"),
    "counting": ("discovery_p_value", "lr_discovery_z", "discovery_count"),
    "fc_poisson": ("fc_acceptance", "fc_interval"),
    "limits": ("upper_limit", "lower_limit", "central_interval"),
}
NAMES = list(chain.from_iterable(MODULES.values()))


def require(*, condition: bool) -> None:
    """Fail a contract check through pytest without removable assert statements."""
    if not condition:
        pytest.fail("Python binding contract mismatch")


def rows() -> list[tuple[str, list[float], list[str], int, str]]:
    """Read bit patterns that one run of the Rust core wrote as hex; none typed here."""
    found = []
    for line in Path(os.environ["RICEMATH_PHYS_STATS_RESULTS"]).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, index, _, args, bits, code, field = line.split("\t")
        name = _native.FUNCTIONS[int(index)][0]
        if name not in NAMES:
            continue
        values = [struct.unpack(">d", bytes.fromhex(v))[0] for v in args.split(",")]
        found.append(
            (
                name + ("_f32" if precision == "f32" else ""),
                values,
                bits.split(","),
                int(code),
                field,
            ),
        )
    return found


def params(name: str) -> list[str]:
    """Return the Rust parameter names of a table row."""
    base = name.removesuffix("_f32")
    return next(p for n, p, _ in _native.FUNCTIONS if n == base).split()


ROWS = rows()


@pytest.mark.parametrize(("name", "args", "bits", "code", "_f"), [r for r in ROWS if not r[3]])
def test_value_bits(name: str, args: list[float], bits: list[str], code: int, _f: str) -> None:
    """Given valid inputs, when Python calls C, then the result has the Rust core bits."""
    require(condition=code == 0)
    result = getattr(stats, name)(*args)
    result = result if isinstance(result, tuple) else (result,)
    expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in bits]
    fmt = "<f" if name.endswith("_f32") else "<d"
    if name.startswith(("discovery_count", "fc_acceptance")):
        require(condition=[float(v) for v in result] == expected)
        return
    require(
        condition=[struct.pack(fmt, v) for v in result] == [struct.pack(fmt, v) for v in expected],
    )


@pytest.mark.parametrize("names", list(MODULES.values()))
def test_error_case_per_module(names: tuple[str, ...]) -> None:
    """Given an error input of a module, then the C status, name and position are raised."""
    cases = [r for r in ROWS if r[3] and r[0].removesuffix("_f32") in names]
    require(condition=bool(cases))
    for name, args, _, code, field in cases:
        with pytest.raises(stats.PhysStatsError) as caught:
            getattr(stats, name)(*args)
        error = caught.value
        require(condition=error.status == code)
        require(condition=error.name == ("" if field == "-" else field))
        require(condition=error.position == ((code >> 8) - 1 if code >> 8 else None))
        native = getattr(_native.LIB, "rm_physstats_" + name)
        output, detail = native.argtypes[-2]._type_(), _native.ErrorDetail()
        raw = [int(v) if p == "n" else v for p, v in zip(params(name), args, strict=True)]
        require(condition=native(*raw, c.byref(output), c.byref(detail)) == code)
        require(condition=error.reason == detail.reason.decode())
        expected = stats.InvalidInputError if code & 255 == 1 else stats.NoValueError
        require(condition=isinstance(error, expected))


def test_every_function_has_a_twin() -> None:
    """Given the row, then each function and its f32 twin is exported."""
    for name in NAMES:
        require(condition=name in WRAPPERS and name + "_f32" in WRAPPERS)
        require(condition=callable(getattr(stats, name)))
