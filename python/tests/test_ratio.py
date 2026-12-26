# Copyright 2026 Kevin J. Rice
"""The ctypes ratio functions against tests/data/count_ratio.tsv."""

from pathlib import Path

import pytest
from pyrmathphysstats import _errors
from pyrmathphysstats._ratio import RATIO

ROWS = Path(__file__).resolve().parents[2] / "tests/data/count_ratio.tsv"
NAMES = {"ratio": "count_ratio_interval", "hardness": "hardness_ratio_interval"}


def rows() -> list[tuple[str, list[str], list[str]]]:
    """Read the reference rows."""
    result = []
    for line in ROWS.read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            name, args, want = line.split("\t")
            result.append((name, args.split("|"), want.split()))
    return result


def call(name: str, args: list[str], suffix: str = "") -> tuple[float, float | None, str]:
    """Call the function of a row."""
    a, b = int(args[0]), int(args[1])
    priors = [float(v) for v in args[6:]] or [0.5, 0.5]
    return RATIO[NAMES[name] + suffix](
        a,
        b,
        float(args[2]),
        float(args[3]),
        float(args[4]),
        args[5],
        *priors,
    )


def close(got: float, want: float, tolerance: float) -> bool:
    """Compare with a relative and an absolute tolerance."""
    return abs(got - want) <= tolerance * (1 + abs(want))


def expect(condition: object, what: object) -> None:
    """Raise AssertionError with `what` when `condition` is false."""
    if not condition:
        message = str(what)
        raise AssertionError(message)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_oracle_rows(suffix: str) -> None:
    """Each oracle row agrees; an absent upper limit is None with kind absent_limit."""
    tolerance = 1e-9 if suffix == "" else 2e-4
    for name, args, want in rows():
        low, high, kind = call(name, args, suffix)
        expect(close(low, float(want[0]), tolerance), (name, args, low))
        if want[1] == "none":
            expect(high is None, (name, args, high))
            expect(kind == "absent_limit", kind)
        else:
            expect(high is not None, (name, args))
            expect(close(float(high or 0.0), float(want[1]), tolerance), (name, args, high))
            expect(kind == "ok", kind)


def test_absent_limit_is_not_a_number() -> None:
    """Zero second count gives an upper limit of None, never a finite number."""
    result = RATIO["count_ratio_interval"](5, 0, 1.0, 1.0, 0.9, "exact")
    expect(result.high is None, result)
    expect(result.kind == "absent_limit", result)
    expect(result.low > 0, result)


def test_invalid_input_raises() -> None:
    """A confidence level outside (0, 1) raises the invalid-input error."""
    with pytest.raises(_errors.InvalidInputError):
        RATIO["count_ratio_interval"](5, 2, 1.0, 1.0, 1.5, "exact")
    with pytest.raises(ValueError, match="method"):
        RATIO["hardness_ratio_interval"](5, 2, 1.0, 1.0, 0.9, "nope")
