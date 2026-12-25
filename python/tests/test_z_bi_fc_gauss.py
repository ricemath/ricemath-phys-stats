# Copyright 2026 Kevin J. Rice
"""Replay of tests/data/z_bi_fc_gauss.tsv through the binomial on/off and Gaussian Feldman-Cousins functions."""

from pathlib import Path

import pytest
import pyrmathphysstats as stats

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "z_bi_fc_gauss.tsv"


def rows(kind: str) -> list[tuple[list[float], list[float]]]:
    out = []
    for line in DATA.read_text().splitlines():
        fields = line.split("\t")
        if line.startswith("#") or fields[0] != kind:
            continue
        out.append(
            ([float(v) for v in fields[1].split("|")], [float(v) for v in fields[2].split()])
        )
    return out


def near(actual: float, expected: float) -> bool:
    return abs(actual - expected) <= 1e-10 * max(1.0, abs(expected))


@pytest.mark.parametrize("args,vals", rows("zbi"))
def test_onoff_bi(args: list[float], vals: list[float]) -> None:
    n_on, n_off, tau = int(args[0]), int(args[1]), args[2]
    p = stats.onoff_p_bi(n_on, n_off, tau)
    assert abs(p - vals[0]) <= 1e-11 * abs(vals[0])
    if n_on == 0:
        with pytest.raises(stats.NoValueError):
            stats.onoff_z_bi(n_on, n_off, tau)
    else:
        assert abs(stats.onoff_z_bi(n_on, n_off, tau) - vals[1]) <= 1e-11 * max(1.0, abs(vals[1]))


@pytest.mark.parametrize("args,vals", rows("fcacc"))
def test_fc_gauss_acceptance(args: list[float], vals: list[float]) -> None:
    lo, hi = stats.fc_gauss_acceptance(args[0], args[1])
    assert near(lo, vals[0]) and near(hi, vals[1])


@pytest.mark.parametrize("args,vals", rows("fcint"))
def test_fc_gauss_interval(args: list[float], vals: list[float]) -> None:
    lo, hi = stats.fc_gauss_interval(args[0], args[1])
    assert near(lo, vals[0]) and near(hi, vals[1])
    slo, shi = stats.fc_gauss_interval_sigma(2.0 * args[0], 2.0, args[1])
    assert near(slo, 2.0 * lo) and near(shi, 2.0 * hi)
    assert len(stats.fc_gauss_interval_f32(args[0], args[1])) == 2


def test_invalid_input() -> None:
    with pytest.raises(stats.InvalidInputError):
        stats.onoff_p_bi(3, 3, 0.0)
    with pytest.raises(stats.InvalidInputError):
        stats.fc_gauss_interval(1.0, 2.0)
    with pytest.raises(stats.InvalidInputError):
        stats.fc_gauss_interval_sigma(1.0, 0.0, 0.9)
