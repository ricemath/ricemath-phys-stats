# Copyright 2026 Kevin J. Rice
"""The pyo3 module pyrmathphysstats._native_pyo3: crate, import and exception classes."""

import importlib.machinery
import importlib.util
import os
import sys
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathphysstats import _errors
from pyrmathphysstats._native import ErrorDetail

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]
CRATE = ROOT / "python" / "pyo3"
NAME = "pyrmathphysstats._native_pyo3"
CLASSES = (
    "PhysStatsError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
FIXED_FIELDS = ("status", "kind", "kind_name", "name", "reason", "position")
STATUSES = [1, 2, 3, 4, 5]


def native_pyo3() -> ModuleType:
    """Load the built extension under its package name, for development use."""
    if NAME in sys.modules:
        return sys.modules[NAME]
    default = CRATE / "target" / "release" / "lib_native_pyo3.so"
    path = Path(os.environ.get("RICEMATH_PHYS_STATS_PYO3", str(default)))
    loader = importlib.machinery.ExtensionFileLoader(NAME, str(path))
    spec = importlib.util.spec_from_file_location(NAME, path, loader=loader)
    require(spec is not None, f"No module spec for {path}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[NAME] = module
    loader.exec_module(module)
    return module


def ctypes_error(code: int, field: str, reason: str) -> _errors.PhysStatsError:
    """Return the exception that the ctypes layer raises for a C status."""
    detail = ErrorDetail(code=code, field=field.encode(), reason=reason.encode())
    with pytest.raises(_errors.PhysStatsError) as caught:
        _errors.check(code, detail)
    return caught.value


def require_same_fields(found: object, expected: object) -> None:
    """Require the class name and every fixed field to be equal."""
    require(type(found).__name__ == type(expected).__name__, f"{found!r} != {expected!r}")
    for field in FIXED_FIELDS:
        require(getattr(found, field) == getattr(expected, field), f"field {field} differs")


def test_pyo3_crate_builds_on_its_own() -> None:
    """The crate has its own lock file, the module name and pinned abi3 pyo3."""
    require((CRATE / "Cargo.lock").is_file(), "python/pyo3/Cargo.lock is missing")
    manifest = tomllib.loads((CRATE / "Cargo.toml").read_text(encoding="utf-8"))
    require(manifest["lib"]["crate-type"] == ["cdylib"], "crate-type is not cdylib")
    require(manifest["lib"]["name"] == "_native_pyo3", "library name is not _native_pyo3")
    pyo3 = manifest["dependencies"]["pyo3"]
    require(pyo3["version"].startswith("="), "pyo3 is not pinned")
    require(set(pyo3["features"]) == {"extension-module"}, "pyo3 features differ")
    require(manifest["features"]["default"] == ["abi3"], "abi3 is not the default feature")


def test_root_workspace_excludes_the_pyo3_crate() -> None:
    """The root workspace excludes python/pyo3 and keeps its members."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    require(root["workspace"]["exclude"] == ["python/pyo3"], "workspace exclude differs")
    require(root["workspace"]["members"] == ["capi", "wasm"], "workspace members changed")


def test_native_module_imports() -> None:
    """The extension imports with the full dotted module name."""
    require(native_pyo3().__name__ == NAME, "module name differs")


@pytest.mark.parametrize("name", CLASSES)
def test_exception_classes_match_the_ctypes_layer(name: str) -> None:
    """Each class has the name and the base class names of the ctypes class."""
    native, ctypes_class = getattr(native_pyo3(), name), getattr(_errors, name)
    require(native.__name__ == ctypes_class.__name__, "class name differs")
    bases = [base.__name__ for base in native.__bases__]
    require(bases == [base.__name__ for base in ctypes_class.__bases__], f"bases {bases}")
    require(native.__module__ == NAME, "class module differs")


@pytest.mark.parametrize("code", [1, 2, 3, 4, 5, 6, 0x101, 0x303, 0x202])
def test_status_maps_to_the_same_exception_class(code: int) -> None:
    """For each C status the class name, fields and message are equal."""
    expected = ctypes_error(code, "mu", "must be finite")
    with pytest.raises(native_pyo3().PhysStatsError) as caught:
        native_pyo3().raise_status(code, "mu", "must be finite")
    require_same_fields(caught.value, expected)
    require(sorted(vars(caught.value)) == sorted(vars(expected)), "field names differ")
    require(str(caught.value) == str(expected), "message differs")


def test_status_classes_equal_the_check_map() -> None:
    """STATUS_CLASSES maps each status to the class name that check() raises."""
    statuses = native_pyo3().STATUS_CLASSES
    require(sorted(statuses) == STATUSES, "statuses differ")
    for status, native in statuses.items():
        expected = type(ctypes_error(status, "", "")).__name__
        require(native.__name__ == expected, f"status {status}")


@pytest.mark.parametrize(
    ("kind", "position", "code"),
    [("invalid_input", 0, 1), ("invalid_input", 2, 0x201), ("no_value", 3, 2)],
)
def test_core_error_maps_to_the_ctypes_class(kind: str, position: int, code: int) -> None:
    """A Rust core error raises the class of the C status of the same error."""
    name = "b" if kind == "invalid_input" else ""
    expected = ctypes_error(code, name, "must be at least 0")
    with pytest.raises(native_pyo3().PhysStatsError) as caught:
        native_pyo3().raise_core_error(kind, "b", "must be at least 0", position)
    require_same_fields(caught.value, expected)


def test_unknown_core_error_kind_is_a_value_error() -> None:
    """An unknown kind name is refused with ValueError."""
    with pytest.raises(ValueError, match="unknown core error kind"):
        native_pyo3().raise_core_error("other", "b", "x")
