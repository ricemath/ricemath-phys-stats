#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Given / When / Then checks of tests/features/physstats_python.feature (plain pytest).

The project has no pytest-bdd; each test carries its scenario name. All uncertain objects are
offline test doubles, and the reference gradients come from tests/data/uncertain_reference.tsv.
"""

import ast
import inspect
import math
import struct
import sys
import types
import warnings
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathphysstats as stats  # noqa: E402
from pyrmathphysstats import _uncertain  # noqa: E402

SINGLE = {
    "asimov_discovery_z",
    "asimov_discovery_z_unc",
    "asimov_exclusion_z",
    "cls_from_q",
    "expected_cls_limit",
    "gross_vitells_p_global",
    "trials_factor",
    "sidak_p_global",
}
STDS = {}


class Lin:
    """Linear test double: nominal, std_dev and independent unit sources."""

    def __init__(self, nominal: float, std_dev: float, terms: dict | None = None) -> None:
        self.nominal, self.std_dev = nominal, std_dev
        self.base = nominal
        self.terms = terms if terms is not None else {id(self): std_dev}

    def _make(self, base: float, terms: dict) -> "Lin":
        out = Lin(base, math.sqrt(sum(v * v for v in terms.values())), terms)
        out.base = base
        return out

    def __sub__(self, other: "Lin | float") -> "Lin":
        if isinstance(other, Lin):
            terms = dict(self.terms)
            for k, v in other.terms.items():
                terms[k] = terms.get(k, 0.0) - v
            return self._make(self.base - other.base, terms)
        return self._make(self.base - float(other), dict(self.terms))

    def __rmul__(self, g: float) -> "Lin":
        return self._make(g * self.base, {k: g * v for k, v in self.terms.items()})

    def __radd__(self, v: float) -> "Lin":
        return self._make(v + self.base, dict(self.terms))

    def __add__(self, other: "Lin | float") -> "Lin":
        terms = dict(self.terms)
        if isinstance(other, Lin):
            for k, v in other.terms.items():
                terms[k] = terms.get(k, 0.0) + v
            return self._make(self.base + other.base, terms)
        return self._make(self.base + other, terms)

    def __rsub__(self, v: float) -> "Lin":
        return self._make(v - self.base, {k: -x for k, x in self.terms.items()})

    def __neg__(self) -> "Lin":
        return self._make(-self.base, {k: -v for k, v in self.terms.items()})

    def spread(self) -> float:
        return math.sqrt(sum(v * v for v in self.terms.values()))


def bits(x: float) -> bytes:
    return struct.pack("<d", x)


def reference_rows() -> list[tuple[str, list[float], float, list[float]]]:
    rows = []
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
        if line.startswith("#"):
            continue
        name, idx, inputs, value, grad = line.split("\t")
        if name in SINGLE and idx == "0":
            rows.append(
                (
                    name,
                    [float(x) for x in inputs.split(";")],
                    float(value),
                    [float(x) for x in grad.split(";")],
                ),
            )
    return rows


def test_plain_python_compatibility() -> None:
    """Scenario: Plain Python compatibility."""
    # Given the baseline plain calls, When they run, Then no uncertainty attribute is probed.
    sys.modules.pop("pyrmathuncertain", None)
    require = stats.asimov_discovery_z(10.0, 100.0)
    assert bits(require) == bits(stats.asimov_discovery_z(10, 100))
    assert "pyrmathuncertain" not in sys.modules
    assert list(inspect.signature(stats.asimov_discovery_z).parameters) == ["s", "b"]
    assert inspect.signature(stats.li_ma_z).parameters["n_on"].annotation is int
    with pytest.raises(stats.InvalidInputError):
        stats.asimov_discovery_z(-1.0, 1.0)

    class Probe:
        def __getattr__(self, name: str) -> float:
            pytest.fail(f"probed {name}")

        def __float__(self) -> float:
            return 10.0

    assert bits(stats.asimov_discovery_z(Probe(), 100.0)) == bits(require)
    with pytest.raises(Exception, match="argument"):
        stats.asimov_discovery_z("x", 1.0)  # type: ignore[arg-type]


def test_mixed_scalar_propagation() -> None:
    """Scenario: Mixed scalar propagation."""
    # Given reference rows, When each position is uncertain, Then std_dev follows the gradient.
    seen = 0
    for name, point, value, grad in reference_rows():
        plain = getattr(stats, name)(*point)
        assert abs(plain - value) <= 1e-9 * max(1.0, abs(value))
        for position in range(len(point)):
            sd = 1e-7 * max(1.0, abs(point[position]))
            args: list = list(point)
            args[position] = Lin(point[position], sd)
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                got = getattr(stats, name)(*args)
            assert bits(got.nominal) == bits(plain)
            assert got.spread() == pytest.approx(abs(grad[position]) * sd, rel=1e-6, abs=1e-30)
            seen += 1
    assert seen > 10
    # all exact: zero deviation
    exact = stats.asimov_discovery_z(Lin(10.0, 0.0), 100.0)
    assert exact.spread() == 0.0
    assert bits(exact.nominal) == bits(stats.asimov_discovery_z(10.0, 100.0))


def fake_covariance(ratio: float) -> types.ModuleType:
    module = types.ModuleType("pyrmathuncertain")
    module.covariance = lambda a, b: a.std_dev * b.std_dev if a is b else ratio * a.std_dev * b.std_dev  # type: ignore[attr-defined]
    return module


def test_python_correlation_survives_composition(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario: Python correlation survives composition."""
    s, b = Lin(10.0, 1e-6), Lin(100.0, 1e-5)
    first = stats.asimov_discovery_z(s, b)
    second = stats.asimov_discovery_z(s, b)
    assert (first - second).spread() == 0.0
    (_, point, _, grad), *_ = reference_rows()
    for ratio in (0.5, -0.5):
        monkeypatch.setitem(sys.modules, "pyrmathuncertain", fake_covariance(ratio))
        x, y = Lin(point[0], 1e-6), Lin(point[1], 1e-5)
        got = stats.asimov_discovery_z(x, y)
        combined = grad[0] * 1e-6, grad[1] * 1e-5
        total = math.hypot(*combined)  # independent sources; the double carries them
        assert got.spread() == pytest.approx(total, rel=1e-6)
        assert got.nominal == pytest.approx(stats.asimov_discovery_z(*point))


def test_python_invalid_inputs_and_failures() -> None:
    """Scenario: Python invalid inputs and failures."""
    for bad in (-1.0, math.inf, math.nan):
        with pytest.raises(ValueError, match="std_dev"):
            stats.asimov_discovery_z(Lin(10.0, bad), 100.0)
    with pytest.raises(ValueError, match="s"):
        stats.asimov_discovery_z(Lin(-10.0, 0.1), 100.0)
    with pytest.raises(TypeError, match="uncertain batch"):
        stats.asimov_discovery_z([Lin(10.0, 0.1)], 100.0)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="std_dev"):
        stats.asimov_discovery_z(Lin(10.0, "x"), 100.0)  # type: ignore[arg-type]


def test_python_near_limit_warnings() -> None:
    """Scenario: Python near-limit warnings."""
    with pytest.warns(stats.NearLimitWarning, match="s:") as caught:
        got = stats.asimov_discovery_z(Lin(0.01, 0.01), 100.0)
    assert issubclass(stats.NearLimitWarning, UserWarning)
    assert caught
    assert got.nominal == pytest.approx(stats.asimov_discovery_z(0.01, 100.0))


class Row:
    def __init__(self, value: float, note: int) -> None:
        self.value, self.std_dev, self.note = value, 0.0, note


def test_python_jump_availability() -> None:
    """Scenario: Python jump availability."""
    # Given a lost output, When the result is assembled, Then it is None with its reason.
    text = lambda note: b"lost at a jump"  # noqa: E731
    x = Lin(1.0, 0.1)
    items = [(x, 1.0, 0.1)]
    out = [Row(2.0, 0), Row(math.nan, _uncertain.NOTE_UNAVAILABLE)]
    got = _uncertain._assemble(out, [0.5, math.nan], items, ["q"], text)  # noqa: SLF001
    assert got[1] is None
    assert got.unavailable == {1: "lost at a jump"}
    assert got[0].spread() == pytest.approx(0.05)


def test_python_interface_and_guardrails() -> None:
    """Scenario: Python interface and guardrails."""
    tree = ast.parse((ROOT / "python/pyrmathphysstats/__init__.pyi").read_text())
    defs = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == "li_ma_z"]
    assert len(defs) == 2
    assert [a.annotation.id for a in defs[0].args.args] == ["int", "int", "float"]
    assert "Uncertain" in ast.unparse(defs[1].args.args[2].annotation)
