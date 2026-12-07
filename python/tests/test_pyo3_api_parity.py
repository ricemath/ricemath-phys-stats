# Copyright 2026 Kevin J. Rice
"""The pyo3 functions against the ctypes layer: names, signatures, results, errors, stubs."""

import array
import ast
import inspect
import json
import math
import os
import re
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

import pytest
from pyrmphysstats import _errors
from pyrmphysstats._functions import WRAPPERS

from .test_pyo3_errors import CRATE, NAME, ROOT, native_pyo3
from .test_replay import require

PACKAGE = ROOT / "python" / "pyrmphysstats"
REALS = (math.nan, -1.0, 0.0, 0.5, 3.0)
COUNTS = (0, 3)
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position")
PROBE = (("normal_sf", (1.5,)), ("poisson_cdf", (3, 2.5)), ("cls_values_f32", (2, 1.0, 1.5)))


def shape(function: Callable[..., object]) -> list[tuple[str, object, object]]:
    """Return the name, kind and default of each parameter, without annotations."""
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


def outcome(function: Callable[..., object], args: tuple[object, ...]) -> object:
    """Return the result, or the exception class name, fields and message."""
    try:
        value = function(*args)
    except _errors.PhysStatsError as error:
        return (type(error).__name__, *(getattr(error, f) for f in FIELDS))
    except Exception as error:  # noqa: BLE001 - the pyo3 classes are not ctypes subclasses
        if type(error).__name__ in {c.__name__ for c in _errors.PhysStatsError.__subclasses__()}:
            return (type(error).__name__, *(getattr(error, f) for f in FIELDS))
        return (type(error).__name__, str(error))
    return repr(value)


def arguments(name: str, real: float, count: object) -> tuple[object, ...]:
    """Fill each count parameter with `count` and each real parameter with `real`."""
    return tuple(
        count if p.annotation is int else real
        for p in inspect.signature(WRAPPERS[name]).parameters.values()
    )


def run_package(code: str, **env: str) -> dict[str, object]:
    """Run `code` in a fresh interpreter with the package on the path; return its JSON."""
    environment = {**os.environ, "PYTHONPATH": str(ROOT / "python"), **env}
    done = subprocess.run(  # noqa: S603 - fixed interpreter and fixed code
        [sys.executable, "-c", code],
        capture_output=True,
        check=True,
        env=environment,
        text=True,
        timeout=50,
    )
    return json.loads(done.stdout)


def test_public_names_and_signatures_match() -> None:
    """Each ctypes name exists in pyo3 with the same parameters and the same error classes."""
    module = native_pyo3()
    require(list(module.NAMES) == list(WRAPPERS), "NAMES differs from the ctypes order")
    for name, wrapper in WRAPPERS.items():
        require(hasattr(module, name), f"{name} is missing from the pyo3 module")
        require(shape(getattr(module, name)) == shape(wrapper), f"{name}: signature differs")
        for real in REALS:
            for count in COUNTS:
                args = arguments(name, real, count)
                found = outcome(getattr(module, name), args)
                expected = outcome(wrapper, args)
                require(found == expected, f"{name}{args}: {found!r} != {expected!r}")


def test_f64_and_f32_forms_exist() -> None:
    """Each f64 function of the ctypes layer has its _f32 form in pyo3 under the same name."""
    module = native_pyo3()
    bases = [name for name in WRAPPERS if not name.endswith("_f32")]
    require(len(bases) == len(WRAPPERS) // 2, "the ctypes layer has an unpaired form")
    for name in bases:
        for form in (name, name + "_f32"):
            require(callable(getattr(module, form, None)), f"{form} is missing")


@pytest.mark.parametrize(
    "value",
    [
        2.0,
        2.5,
        -1,
        2**32,
        math.inf,
        [2],
        array.array("d", [2.0]),
        array.array("I", [2]),
        memoryview(b"\x02\x00\x00\x00"),
        b"\x02",
        "2",
    ],
    ids=repr,
)
def test_buffer_protocol_inputs(value: object) -> None:
    """No ctypes function takes a slice; a buffer, list or bad count raises the ctypes class."""
    for name, wrapper in WRAPPERS.items():
        kinds = {p.annotation for p in inspect.signature(wrapper).parameters.values()}
        require(kinds <= {int, float}, f"{name} takes a slice; add a buffer case for it")
    module = native_pyo3()
    for name in ("poisson_pmf", "poisson_pmf_f32", "li_ma_z", "fc_interval_f32"):
        args = arguments(name, 0.5, 2)
        args = (value, *args[1:])
        found = outcome(getattr(module, name), args)
        expected = outcome(WRAPPERS[name], args)
        require(found == expected, f"{name}({value!r}): {found!r} != {expected!r}")


def test_package_selects_the_pyo3_module() -> None:
    """With the extension importable, the package functions come from _native_pyo3."""
    path = Path(native_pyo3().__file__)
    code = f"""
import importlib.machinery, importlib.util, json, sys
loader = importlib.machinery.ExtensionFileLoader({NAME!r}, {str(path)!r})
spec = importlib.util.spec_from_file_location({NAME!r}, {str(path)!r}, loader=loader)
module = importlib.util.module_from_spec(spec)
sys.modules[{NAME!r}] = module
loader.exec_module(module)
import pyrmphysstats as p
print(json.dumps({{
    "same": all(getattr(p, n) is getattr(module, n) for n in module.NAMES),
    "errors": p.InvalidInputError is module.InvalidInputError,
    "ctypes_loaded": "pyrmphysstats._native" in sys.modules,
    "all": len(p.__all__) + len(p.PART_TWO),
    "version": p.__version__,
    "values": [repr(getattr(p, n)(*a)) for n, a in {PROBE!r}],
}}))
"""
    found = run_package(code, RICEMATH_PHYS_STATS_LIB="/nonexistent/lib.so")
    require(found["same"] is True, "a package function is not the pyo3 function")
    require(found["errors"] is True, "the package error classes are not the pyo3 classes")
    require(found["ctypes_loaded"] is False, "the pyo3 route loaded the ctypes layer")
    require(found["all"] == len(WRAPPERS), "the package lists the wrong number of names")
    expected = [repr(getattr(native_pyo3(), n)(*a)) for n, a in PROBE]
    require(found["values"] == expected, "the package values differ from pyo3")


def test_package_falls_back_to_ctypes() -> None:
    """With the pyo3 import made to fail, the package uses ctypes and returns the same values."""
    code = f"""
import json, sys
sys.modules[{NAME!r}] = None
import pyrmphysstats as p
from pyrmphysstats import _errors, _functions
print(json.dumps({{
    "same": all(getattr(p, n) is f for n, f in _functions.WRAPPERS.items()),
    "errors": p.InvalidInputError is _errors.InvalidInputError,
    "version": p.__version__,
    "values": [repr(getattr(p, n)(*a)) for n, a in {PROBE!r}],
}}))
"""
    found = run_package(code)
    require(found["same"] is True, "a package function is not the ctypes function")
    require(found["errors"] is True, "the package error classes are not the ctypes classes")
    module = native_pyo3()
    require(found["version"] == module.__version__, "the two versions differ")
    expected = [repr(getattr(module, n)(*a)) for n, a in PROBE]
    require(found["values"] == expected, "the ctypes values differ from pyo3")


def stub_functions(path: Path) -> dict[str, list[tuple[str, object]]]:
    """Return each function of a stub with its parameter names and default sources."""
    tree = ast.parse(path.read_text(encoding="utf-8"))
    found = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            params = node.args.args
            defaults = [inspect.Parameter.empty] * (len(params) - len(node.args.defaults))
            defaults += [ast.literal_eval(d) for d in node.args.defaults]
            found[node.name] = [(a.arg, d) for a, d in zip(params, defaults, strict=True)]
    return found


def test_stubs_match_the_module() -> None:
    """Each pyo3 function is in both stubs with the same parameter names and defaults."""
    module = native_pyo3()
    module_stub = stub_functions(PACKAGE / "_native_pyo3.pyi")
    package_stub = stub_functions(PACKAGE / "__init__.pyi")
    functions = {n for n in dir(module) if inspect.isbuiltin(getattr(module, n))}
    require(set(module_stub) == functions, f"stub names differ: {set(module_stub) ^ functions}")
    require(set(package_stub) == set(module.NAMES), "package stub names differ")
    for name in functions:
        params = [(p.name, p.default) for p in inspect.signature(getattr(module, name)).parameters.values()]
        require(module_stub[name] == params, f"{name}: module stub differs")
        if name in package_stub:
            require(package_stub[name] == params, f"{name}: package stub differs")


def test_no_unsafe_and_gil_released() -> None:
    """The sources have no unsafe code and no numpy crate; every function runs under detach."""
    sources = {p.name: p.read_text(encoding="utf-8") for p in (CRATE / "src").glob("*.rs")}
    for name, text in sources.items():
        code = re.sub(r"//.*", "", text)
        require(re.search(r"\bunsafe\b", code) is None, f"{name} has unsafe code")
        require("forbid(unsafe_code)" in text or name != "lib.rs", "lib.rs does not forbid unsafe")
    require("numpy" not in (CRATE / "Cargo.toml").read_text(encoding="utf-8"), "numpy crate found")
    require("numpy" not in (CRATE / "Cargo.lock").read_text(encoding="utf-8"), "numpy in Cargo.lock")
    functions = sources["functions.rs"]
    # pyo3 0.30 names `allow_threads` as `Python::detach`.
    require(".detach(" in functions, "the math does not release the GIL")
    form = functions[functions.index("macro_rules! form") :]
    form = form[: form.index("macro_rules! exports")]
    require("call(m," in form, "a generated function bypasses the GIL-free call")
    require(form.count("ricemath_phys_stats::") == 1, "a function calls the core outside call()")
