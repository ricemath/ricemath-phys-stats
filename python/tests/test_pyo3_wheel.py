# Copyright 2026 Kevin J. Rice
"""Check the maturin wheel: pyo3 module in use, replay bits, contents, build files and docs."""

import importlib.util
import os
import re
import tomllib
import zipfile
from pathlib import Path
from types import ModuleType

import pyrmathphysstats as stats
import pytest

PYTHON_DIR = Path(__file__).resolve().parents[1]
ROOT = PYTHON_DIR.parent
WORKFLOW = ROOT / ".github" / "workflows" / "wheels.yml"
CTYPES_LAYER = (
    "pyrmathphysstats/__init__.py",
    "pyrmathphysstats/_errors.py",
    "pyrmathphysstats/_functions.py",
    "pyrmathphysstats/_missing.py",
    "pyrmathphysstats/_native.py",
)
# The platforms of the wheels workflow before the maturin change (cibuildwheel matrix).
PLATFORMS = {
    ("ubuntu-24.04", "x86_64"),
    ("ubuntu-24.04-arm", "aarch64"),
    ("macos-15-intel", "x86_64"),
    ("macos-15", "arm64"),
    ("windows-2022", "AMD64"),
}


def require(condition: object, message: str) -> None:
    """Raise a persistent contract failure without relying on removable assertions."""
    if not condition:
        raise AssertionError(message)


def installed_wheel() -> Path:
    """Return the wheel that the gate installed, or skip outside the gate wheel step."""
    wheel = os.environ.get("PYRMATHPHYSSTATS_WHEEL")
    if not wheel:
        pytest.skip("PYRMATHPHYSSTATS_WHEEL is not set: run by the gate wheel step only")
    return Path(wheel)


def load_replay() -> ModuleType:
    """Load test_replay.py from this folder as a plain module (importlib mode has no package)."""
    spec = importlib.util.spec_from_file_location(
        "replay_rows",
        Path(__file__).with_name("test_replay.py"),
    )
    require(spec is not None and spec.loader is not None, "test_replay.py cannot load")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_installed_wheel_uses_compiled_module() -> None:
    """Given the installed wheel, when pyrmathphysstats imports, then _native_pyo3 is in use."""
    installed_wheel()
    native = importlib.import_module("pyrmathphysstats._native_pyo3")
    require(stats.normal_sf is native.normal_sf, "pyrmathphysstats does not use _native_pyo3")
    require(stats.PhysStatsError is native.PhysStatsError, "error classes are not from pyo3")
    require(re.search(r"_native_pyo3\.(abi3\.so|pyd)$", str(native.__file__)), str(native.__file__))
    location = Path(str(native.__file__)).resolve()
    require(PYTHON_DIR not in location.parents, f"not the installed wheel: {location}")


def test_replay_through_pyo3_equal_bits() -> None:
    """Given the installed wheel, when the fixtures replay through pyo3, then all bits agree."""
    installed_wheel()
    replay = load_replay()
    rows, end_count = replay.load_rows()
    require(len(rows) == end_count, f"R count {len(rows)} differs from END {end_count}")
    require({row.precision for row in rows} == {"f64", "f32"}, "both precisions must replay")
    native = importlib.import_module("pyrmathphysstats._native_pyo3")
    require(stats.normal_sf_f32 is native.normal_sf_f32, "pyo3 is not in use")
    differences = [text for row in rows if (text := replay.compare_call(row)) is not None]
    require(not differences, "\n".join(differences[:10]))


def test_wheel_contents() -> None:
    """Given the built wheel, when its file list is read, then abi3 pyo3 and ctypes files are in."""
    wheel = installed_wheel()
    require(re.search(r"-cp311-abi3-", wheel.name), f"wheel is not abi3: {wheel.name}")
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
    extension = [
        name for name in names if re.fullmatch(r"pyrmathphysstats/_native_pyo3\..*(so|pyd)", name)
    ]
    require(len(extension) == 1, f"wheel lacks the _native_pyo3 extension: {names}")
    require(".abi3." in extension[0] or extension[0].endswith(".pyd"), extension[0])
    missing = [name for name in CTYPES_LAYER if name not in names]
    require(not missing, f"wheel lacks ctypes layer files {missing}")


def test_pyproject_uses_maturin() -> None:
    """Given python/pyproject.toml, when parsed, then maturin builds the pyo3 module."""
    data = tomllib.loads((PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8"))
    require(data["build-system"]["build-backend"] == "maturin", str(data["build-system"]))
    maturin = data["tool"]["maturin"]
    require(maturin["bindings"] == "pyo3", str(maturin))
    require(maturin["module-name"] == "pyrmathphysstats._native_pyo3", str(maturin))
    cargo = tomllib.loads((PYTHON_DIR / "pyo3" / "Cargo.toml").read_text(encoding="utf-8"))
    features = cargo["dependencies"]["pyo3"]["features"]
    require(any(feature.startswith("abi3") for feature in features), str(features))


def test_wheels_workflow_publishes_on_py_tag() -> None:
    """Given wheels.yml, when read, then maturin builds the platforms and publish uses no secret."""
    text = WORKFLOW.read_text(encoding="utf-8")
    require(
        re.search(r"uses: PyO3/maturin-action@[0-9a-f]{40}\b", text),
        "maturin-action is not used",
    )
    pairs = set(re.findall(r"- os: (\S+)\n\s+arch: (\S+)", text))
    require(pairs >= PLATFORMS, f"missing platforms {PLATFORMS - pairs}")
    lowered = text.lower().replace("id-token", "")
    for word in ("secrets.", "twine", "upload-pypi", "password", "token"):
        lines = [
            line
            for line in lowered.splitlines()
            if word in line and not line.lstrip().startswith("#")
        ]
        require(not lines, f"wheels.yml mentions {word!r}: {lines}")
    require(text.count("id-token: write") == 1, "id-token: write must appear once")
    require("environment:\n      name: pypi" in text, "publish must use the environment pypi")
    require("pypa/gh-action-pypi-publish@" in text, "publish action is missing")


def test_wheels_workflow_builds_musl_for_the_arch_and_checks_libc() -> None:
    """Given wheels.yml, when read, then maturin gets a target and musllinux wheels are checked."""
    text = WORKFLOW.read_text(encoding="utf-8")
    after_action = text.split("uses: PyO3/maturin-action@", 1)[1]
    step = after_action.split("      # The musllinux wheels", 1)[0]
    require(
        "          target: ${{ runner.os == 'Linux' && matrix.arch || '' }}" in step,
        "maturin-action must get target: matrix.arch on Linux and empty elsewhere",
    )
    require("manylinux: ${{ matrix.manylinux }}" in step, "maturin-action keeps manylinux input")
    check = text.split("name: check that the musllinux wheels need no glibc objects", 1)
    require(len(check) > 1, "the musllinux glibc check step is missing")
    body = check[1].split("      # The replay test", 1)[0]
    require("matrix.manylinux == 'musllinux_1_2'" in body, "the check runs only for musllinux")
    require("readelf -d" in body, "the check must run readelf -d")
    require(
        "libc\\.so\\.6" in body and "ld-linux" in body,
        "the check must name libc.so.6 and ld-linux",
    )
    require("exit 1" in body, "the check must fail the step")
    require("'*.so*'" in body, "the check must look at shared objects")


def test_docs_state_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the pyo3 module and the ctypes fallback."""
    text = " ".join((ROOT / "docs" / "python.md").read_text(encoding="utf-8").lower().split())
    require("the wheel uses the compiled pyo3 module" in text, "docs/python.md: compiled module")
    require("the ctypes layer is the fallback" in text, "docs/python.md: ctypes fallback")
