"""Given the C build, verify the Python ABI against native Rust results."""

import ast
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_phys_stats as stats
from ricemath_phys_stats import _native

ROOT = Path(__file__).resolve().parents[2]


def cases() -> list[tuple[str, list[float | int], list[str], int, str]]:
    """Read hex bit patterns emitted by one run of the Rust core, never Python."""
    rows = []
    for line in Path(os.environ["RICEMATH_PHYS_STATS_RESULTS"]).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, index, _, args, bits, code, field = line.split("\t")
        name = _native.FUNCTIONS[int(index)][0]
        if int(index) >= 16:
            continue
        values = [struct.unpack(">d", bytes.fromhex(v))[0] for v in args.split(",")]
        values = [
            int(v) if p.startswith("n_o") else v
            for p, v in zip(_native.FUNCTIONS[int(index)][1].split(), values, strict=True)
        ]
        rows.append(
            (
                name + ("_f32" if precision == "f32" else ""),
                values,
                bits.split(","),
                int(code),
                field,
            )
        )
    return rows


@pytest.mark.parametrize(("name", "args", "bits", "code", "field"), cases())
def test_rust_bits(
    name: str, args: list[float | int], bits: list[str], code: int, field: str
) -> None:
    """Given Rust inputs, when Python calls C, then values and errors agree."""
    if code:
        with pytest.raises(stats.PhysStatsError) as caught:
            getattr(stats, name)(*args)
        error = caught.value
        assert error.status == code
        assert error.name == ("" if field == "-" else field)
        assert error.position == ((code >> 8) - 1 if code >= 256 else None)
        assert error.reason
        assert isinstance(error, stats.InvalidInputError if code & 255 == 1 else stats.NoValueError)
        return
    result = getattr(stats, name)(*args)
    result = result if isinstance(result, tuple) else (result,)
    expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in bits]
    fmt = "<f" if name.endswith("_f32") else "<d"
    assert [struct.pack(fmt, v) for v in result] == [struct.pack(fmt, v) for v in expected]


def test_stubs_and_version() -> None:
    """Given public exports, then stubs match signatures and Cargo version."""
    tree = ast.parse((ROOT / "python/ricemath_phys_stats/__init__.pyi").read_text())
    declarations = {node.name: node for node in tree.body if hasattr(node, "name")}
    for name in stats.__all__:
        assert name in declarations
        if isinstance(declarations[name], ast.FunctionDef):
            assert list(inspect.signature(getattr(stats, name)).parameters) == [
                arg.arg for arg in declarations[name].args.args
            ]
    version = next(
        line
        for line in (ROOT / "Cargo.toml").read_text().splitlines()
        if line.startswith("version = ")
    ).split('"')[1]
    assert stats.__version__ == version


def test_missing_library() -> None:
    """Given an explicit absent library, then import reports both lookup places."""
    env = dict(os.environ, RICEMATH_PHYS_STATS_LIB=str(ROOT / "target/absent-library"))
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_phys_stats"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert "absent-library" in result.stderr
    assert "target/release" in result.stderr
