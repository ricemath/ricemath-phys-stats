# Copyright 2026 Kevin J. Rice
"""Replay of tests/data/z_bi_fc_gauss.tsv through the on/off and Feldman-Cousins functions."""

from pathlib import Path

import pyrmathphysstats as stats
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "z_bi_fc_gauss.tsv"
PAIR = 2


def require(*, condition: bool) -> None:
    """Fail the test when the condition is false, even under python -O."""
    if not condition:
        raise AssertionError


def rows(kind: str) -> list[tuple[list[float], list[float]]]:
    """Read the reference rows of one kind."""
    out = []
    for line in DATA.read_text().splitlines():
        fields = line.split("\t")
        if line.startswith("#") or fields[0] != kind:
            continue
        args = [float(v) for v in fields[1].split("|")]
        out.append((args, [float(v) for v in fields[2].split()]))
    return out


def near(actual: float, expected: float) -> bool:
    """Say whether two values agree to the tolerance of the Rust test."""
    return abs(actual - expected) <= 1e-10 * max(1.0, abs(expected))


@pytest.mark.parametrize(("args", "vals"), rows("zbi"))
def test_onoff_bi(args: list[float], vals: list[float]) -> None:
    """Given a reference row, when called, then p and Z match."""
    n_on, n_off, tau = int(args[0]), int(args[1]), args[2]
    p = stats.onoff_p_bi(n_on, n_off, tau)
    require(condition=abs(p - vals[0]) <= 1e-11 * abs(vals[0]))
    if n_on == 0:
        with pytest.raises(stats.NoValueError):
            stats.onoff_z_bi(n_on, n_off, tau)
    else:
        z = stats.onoff_z_bi(n_on, n_off, tau)
        require(condition=abs(z - vals[1]) <= 1e-11 * max(1.0, abs(vals[1])))


@pytest.mark.parametrize(("args", "vals"), rows("fcacc"))
def test_fc_gauss_acceptance(args: list[float], vals: list[float]) -> None:
    """Given a reference row, when called, then the range matches."""
    lo, hi = stats.fc_gauss_acceptance(args[0], args[1])
    require(condition=near(lo, vals[0]))
    require(condition=near(hi, vals[1]))


@pytest.mark.parametrize(("args", "vals"), rows("fcint"))
def test_fc_gauss_interval(args: list[float], vals: list[float]) -> None:
    """Given a reference row, when called, then the interval matches and sigma scales it."""
    lo, hi = stats.fc_gauss_interval(args[0], args[1])
    require(condition=near(lo, vals[0]))
    require(condition=near(hi, vals[1]))
    slo, shi = stats.fc_gauss_interval_sigma(2.0 * args[0], 2.0, args[1])
    require(condition=near(slo, 2.0 * lo))
    require(condition=near(shi, 2.0 * hi))
    require(condition=len(stats.fc_gauss_interval_f32(args[0], args[1])) == PAIR)


def test_invalid_input() -> None:
    """Given bad inputs, when called, then InvalidInputError is raised."""
    with pytest.raises(stats.InvalidInputError):
        stats.onoff_p_bi(3, 3, 0.0)
    with pytest.raises(stats.InvalidInputError):
        stats.fc_gauss_interval(1.0, 2.0)
    with pytest.raises(stats.InvalidInputError):
        stats.fc_gauss_interval_sigma(1.0, 0.0, 0.9)
