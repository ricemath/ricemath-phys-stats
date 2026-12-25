# Copyright 2026 Kevin J. Rice
"""The ctypes fraction, beta, Cash and W functions against tests/data/fraction_cash.tsv."""

from typing import Any
from pathlib import Path

import pytest
from pyrmathphysstats import _errors
from pyrmathphysstats._fraction_cash import FRACTION_CASH

ROWS = Path(__file__).resolve().parents[2] / "tests/data/fraction_cash.tsv"
ABSOLUTE = 1e-14
SINGLE = 1e-5
# The relative tolerances of tests/fraction_cash.rs.
TOLERANCE = {
    "beta_cdf": 1e-9,
    "beta_quantile": 1e-12,
    "bayes": 1e-11,
    "median": 1e-11,
    "exact": 1e-10,
    "wilson": 1e-10,
    "cstat_expected": 1e-9,
    "cash": 1e-13,
    "cstat": 1e-13,
    "wstat": 1e-12,
}
CALLS = {
    "bayes": "fraction_interval_bayes",
    "median": "fraction_median_bayes",
    "exact": "fraction_interval_exact",
    "wilson": "fraction_interval_wilson",
}


def rows() -> list[tuple[str, str, list[float]]]:
    """Read the reference rows."""
    result = []
    for line in ROWS.read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            name, args, want = line.split("\t")
            result.append((name, args, [float(v) for v in want.split()]))
    return result


def run(name: str, args: str) -> Any:
    """Call the function of a row with its arguments."""
    function = FRACTION_CASH[CALLS.get(name, name)]
    parts = args.split("|")
    if name in {"cash", "cstat"}:
        return function([int(v) for v in parts[0].split()], [float(v) for v in parts[1].split()])
    if name == "wstat":
        on, off = ([int(v) for v in p.split()] for p in parts[:2])
        return function(on, off, float(parts[2]), [float(v) for v in parts[3].split()])
    if name == "cstat_expected":
        return function([float(v) for v in args.split()])
    numbers = [float(v) for v in parts]
    if name in CALLS:
        numbers[0], numbers[1] = int(numbers[0]), int(numbers[1])
    return function(*numbers)


@pytest.mark.parametrize(("name", "args", "want"), rows())
def test_row_matches_reference(name: str, args: str, want: list[float]) -> None:
    """Given a reference row, when called, then the result is within the Rust test tolerance."""
    got = run(name, args)
    got = list(got) if isinstance(got, tuple) else [got]
    if len(got) != len(want):
        message = f"{name} {args}: {len(got)} values, wanted {len(want)}"
        raise AssertionError(message)
    for g, w in zip(got, want, strict=True):
        check_close(g, w, TOLERANCE[name] * abs(w) + ABSOLUTE, f"{name} {args}")


def check_close(got: float, want: float, bound: float, what: str) -> None:
    """Raise when the two numbers differ by more than the bound."""
    if abs(got - want) > bound:
        message = f"{what}: got {got}, wanted {want}"
        raise AssertionError(message)


def test_f32_runs() -> None:
    """Given single precision, when called, then the result is close to double precision."""
    low, high = FRACTION_CASH["fraction_interval_wilson_f32"](3, 10, 0.9)
    want = FRACTION_CASH["fraction_interval_wilson"](3, 10, 0.9)
    check_close(low, want[0], SINGLE, "wilson low")
    check_close(high, want[1], SINGLE, "wilson high")


def test_invalid_inputs_raise() -> None:
    """Given an invalid input, when called, then an error is raised and no value returned."""
    with pytest.raises(_errors.InvalidInputError):
        FRACTION_CASH["fraction_interval_exact"](11, 10, 0.9)
    with pytest.raises(_errors.InvalidInputError):
        FRACTION_CASH["cash"]([1, 2], [1.0, -1.0])
    with pytest.raises(ValueError, match="same length"):
        FRACTION_CASH["cstat"]([1, 2], [1.0])
    with pytest.raises(ValueError, match="uint32"):
        FRACTION_CASH["fraction_median_bayes"](-1, 10)
