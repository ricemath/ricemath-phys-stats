# Copyright 2026 Kevin J. Rice
"""Number-type selection and index coverage through the public package."""

import ast
import csv
import subprocess
import sys
import typing
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path

import pyrmathphysstats as stats
import pytest
from pyrmathphysstats._number_dispatch import _is_float32
from pyrmathphysstats._number_forms import DEFINITIONS

from .number_form_examples import EXAMPLES
from .test_replay import require


def test_integer_precision() -> None:
    """Given an inexact integer, when rounded input is requested, then it is refused."""
    with pytest.raises(ValueError, match="exactly"):
        stats.normal_sf(2**53 + 1)
    with pytest.raises(ValueError, match="exactly"):
        stats.asimov_discovery_z(2**53 + 1, 1.0)


def test_fraction_and_bool() -> None:
    """Fractions select rounded ratios; booleans and zero denominators are refused."""
    require(stats.normal_sf(Fraction(1, 2)) == stats.normal_sf(0.5), "fraction differs")
    with pytest.raises(TypeError, match="bool"):
        stats.normal_sf(bool(1))
    with pytest.raises(ZeroDivisionError):
        stats.normal_sf(Fraction(1, 0))


def test_numpy_selection() -> None:
    """All float32 real inputs select the existing f32 backend, including keyword calls."""
    np = pytest.importorskip("numpy")
    require(
        stats.normal_sf(z=np.float32(0.1)) == stats.normal_sf_f32(float(np.float32(0.1))),
        "float32 dispatch differs",
    )
    require(stats.normal_sf(1e40) == 0.0, "wide input differs")
    with pytest.raises(ValueError, match="range of f32"):
        stats.normal_sf_f32(1e40)


def _outcome(function: Callable[..., object], args: list[object]) -> object:
    """Compare results or domain failures for examples outside a form's domain."""
    try:
        return function(*args)
    except (ValueError, ArithmeticError) as error:
        return type(error).__name__, str(error)


def _convert(value: object, form: str) -> object:
    """Convert real example values without changing integer count arguments."""
    if isinstance(value, list):
        return [_convert(v, form) for v in value]
    if not isinstance(value, float):
        return value
    if form == "ratio":
        return Fraction(str(value))
    if form == "integer":
        return int(value)
    return pytest.importorskip("numpy").float32(value)


def _plain(value: object) -> object:
    """Widen selected real inputs for the reference backend call."""
    if isinstance(value, list):
        return [_plain(v) for v in value]
    return float(value) if isinstance(value, Fraction) or _is_float32(value) else value


@pytest.mark.parametrize("form", ["ratio", "integer", "f32"])
def test_index_examples(form: str) -> None:
    """Given each index example, when a form runs, then it agrees with the existing backend."""
    for name, example in EXAMPLES:
        values = list(ast.literal_eval("(" + example + ",)"))
        selected = [_convert(v, form) for v in values]
        expected = [_plain(v) for v in selected]
        if form == "integer":
            # Integer real inputs are widened in the reference while counts stay integer.
            expected = [
                float(v) if isinstance(old, float) and isinstance(v, int) else v
                for old, v in zip(values, expected, strict=True)
            ]
        public = getattr(stats, name)
        backend = getattr(stats, name + "_f32") if form == "f32" else public.__wrapped__
        require(
            _outcome(public, selected) == _outcome(backend, expected),
            f"{name} {form} differs for {selected!r}",
        )


def test_index_coverage() -> None:
    """Given the shared index, every real form has dispatch and an example or a page reason."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    defined = {row[0]: row for row in DEFINITIONS}
    examples = dict(EXAMPLES)
    with (root / "docs/number-forms.tsv").open() as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            name = row["function"]
            if name not in defined:
                require(name in page, f"{name} needs a page reason")
                continue
            require(name in examples, f"{name} has no example test")
            require(defined[name][2:] == (row["f32"], row["ratio"], row["integer"]), name)
            require(callable(getattr(stats, name)), f"{name} has no public dispatch")
            if row["f32"] != "-":
                require(callable(getattr(stats, name + "_f32")), f"{name} has no f32 form")


@pytest.mark.parametrize(("name", "example"), EXAMPLES)
def test_each_rounded_form_rejects_large_integer(name: str, example: str) -> None:
    """Given 2^53+1 at a real input, each rounded form refuses it before calculation."""
    definition = next(row for row in DEFINITIONS if row[0] == name)
    kinds = definition[1]
    args = list(ast.literal_eval("(" + example + ",)"))
    position = next(i for i, kind in enumerate(kinds) if kind in {"real", "list"})
    args[position] = [2**53 + 1] if kinds[position] == "list" else 2**53 + 1
    with pytest.raises(ValueError, match="exactly"):
        getattr(stats, name)(*args)


def test_no_numpy_import() -> None:
    """Given a fresh interpreter, plain and ratio calls do not import numpy."""
    subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; import pyrmathphysstats as s; from fractions import Fraction; "
                "s.normal_sf(0.5); s.normal_sf(Fraction(1,2)); "
                "assert 'numpy' not in sys.modules"
            ),
        ],
        check=True,
        timeout=10,
    )


def test_lazy_lookup_rejects_unknown_name() -> None:
    """The module lookup hook refuses names outside the generated number forms."""
    with pytest.raises(AttributeError, match="no attribute"):
        typing.cast("typing.Any", stats).__getattr__("missing_number_form")


@pytest.mark.parametrize("name", ["count_ratio_interval", "hardness_ratio_interval"])
def test_ratio_interval_priors_select_precision(name: str) -> None:
    """Real priors in the variadic binding participate in precision selection."""
    np = pytest.importorskip("numpy")
    public = getattr(stats, name)
    plain = public.__wrapped__
    args = [5, 2, np.float32(1), np.float32(1), np.float32(0.9), "bayes"]
    require(public(*args, 0.5, 0.5) == plain(*args, 0.5, 0.5), "float priors need f64")
    require(
        public(*args, np.float32(0.5), np.float32(0.5))
        == getattr(stats, name + "_f32")(*args, 0.5, 0.5),
        "float32 priors need f32",
    )
    with pytest.raises(ValueError, match="exactly"):
        public(*args, 2**53 + 1, 0.5)
