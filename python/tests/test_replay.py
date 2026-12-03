# Copyright 2026 Kevin J. Rice
"""Replay every native Rust fixture record through the public Python package."""

import os
import re
import struct
from pathlib import Path
from typing import NamedTuple
from unittest.mock import patch

import ricemath_phys_stats as stats

# In native function-number order; integer positions are independent of the binding table.
RECORD_COLUMNS = 8
FUNCTIONS = {
    "asimov_discovery_z": (stats.asimov_discovery_z, ()),
    "asimov_discovery_z_unc": (stats.asimov_discovery_z_unc, ()),
    "asimov_exclusion_z": (stats.asimov_exclusion_z, ()),
    "normal_sf": (stats.normal_sf, ()),
    "normal_cdf": (stats.normal_cdf, ()),
    "z_from_p": (stats.z_from_p, ()),
    "p_value_from_q": (stats.p_value_from_q, ()),
    "p_value_q_tilde": (stats.p_value_q_tilde, ()),
    "cls_from_q": (stats.cls_from_q, ()),
    "expected_cls_limit": (stats.expected_cls_limit, ()),
    "gross_vitells_p_global": (stats.gross_vitells_p_global, ()),
    "trials_factor": (stats.trials_factor, ()),
    "sidak_p_global": (stats.sidak_p_global, ()),
    "li_ma_z": (stats.li_ma_z, (0, 1)),
    "onoff_profile_b": (stats.onoff_profile_b, (0, 1)),
    "onoff_q": (stats.onoff_q, (0, 1)),
    "poisson_pmf": (stats.poisson_pmf, (0,)),
    "poisson_cdf": (stats.poisson_cdf, (0,)),
    "poisson_sf": (stats.poisson_sf, (0,)),
    "cls_values": (stats.cls_values, (0,)),
    "cls_upper_limit": (stats.cls_upper_limit, (0,)),
    "cls_expected_limits": (stats.cls_expected_limits, ()),
    "discovery_p_value": (stats.discovery_p_value, (0,)),
    "lr_discovery_z": (stats.lr_discovery_z, (0,)),
    "discovery_count": (stats.discovery_count, ()),
    "fc_acceptance": (stats.fc_acceptance, ()),
    "fc_interval": (stats.fc_interval, (0,)),
    "upper_limit": (stats.upper_limit, (0,)),
    "lower_limit": (stats.lower_limit, (0,)),
    "central_interval": (stats.central_interval, (0,)),
}


class ReplayRow(NamedTuple):
    """One decoded call, with results stored as the original f64 hex patterns."""

    precision: str
    function: str
    label: str
    args: tuple[float | int, ...]
    bits: str
    status: int
    field: str


def require(condition: object, message: str) -> None:
    """Raise a persistent contract failure without relying on removable assertions."""
    if not condition:
        raise AssertionError(message)


def decode_numbers(text: str) -> tuple[float, ...]:
    """Decode native f64 bits, including widened f32 values and integer results."""
    if text == "-":
        return ()
    words = text.split(",")
    require(all(re.fullmatch(r"[0-9a-f]{16}", word) for word in words), text)
    return tuple(struct.unpack(">d", bytes.fromhex(word))[0] for word in words)


def decode_line(line: str) -> ReplayRow:
    """Decode an R line and convert only the specified uint32 argument positions."""
    columns = line.split("\t")
    require(len(columns) == RECORD_COLUMNS, f"R column count: {line}")
    tag, precision, index, label, args_text, bits, status, field = columns
    require(tag == "R", f"Unexpected record: {line}")
    require(precision in {"f64", "f32"}, f"Unknown precision: {precision}")
    require(re.fullmatch(r"0|[1-9][0-9]*", index), f"Invalid function ID: {index}")
    require(int(index) < len(FUNCTIONS), f"Unknown function ID: {index}")
    name = tuple(FUNCTIONS)[int(index)]
    _, integer_positions = FUNCTIONS[name]
    values = decode_numbers(args_text)
    for position in integer_positions:
        value = values[position]
        require(value.is_integer() and 0 <= value < 2**32, f"Invalid uint32: {value}")
    args = tuple(int(v) if i in integer_positions else v for i, v in enumerate(values))
    decode_numbers(bits)
    require(re.fullmatch(r"0|[1-9][0-9]*", status), f"Invalid status: {status}")
    return ReplayRow(precision, name, label, args, bits, int(status), field)


def load_rows() -> tuple[list[ReplayRow], int]:
    """Require the gate's native stream and its single final END count."""
    path = os.environ.get("RICEMATH_PHYS_STATS_RESULTS")
    if not path:
        message = "RICEMATH_PHYS_STATS_RESULTS must name the native fixture_results.tsv"
        raise AssertionError(message)
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    require(lines and re.fullmatch(r"END [0-9]+", lines[-1]), "Missing final END count")
    return [decode_line(line) for line in lines[:-1]], int(lines[-1].split()[1])


def compare_call(row: ReplayRow) -> str | None:
    """Return one call's mismatch, or None when status, result bits and field agree."""
    function, _ = FUNCTIONS[row.function]
    if row.precision == "f32":
        function = getattr(stats, row.function + "_f32")
    status, field, bits = 0, "-", "-"
    try:
        result = function(*row.args)
        values = result if isinstance(result, tuple) else (result,)
        bits = ",".join(struct.pack(">d", float(value)).hex() for value in values) or "-"
    except stats.PhysStatsError as error:
        status, field = error.status, error.name or "-"
    expected = (row.status, row.field, row.bits)
    actual = (status, field, bits)
    if actual == expected:
        return None
    return f"{row.precision} {row.function} {row.label}: expected {expected}; got {actual}"


def test_fixture_rows_replay() -> None:
    """Given native rows, when replayed, then all status, field and result bits agree."""
    rows, _ = load_rows()
    differences = [difference for row in rows if (difference := compare_call(row)) is not None]
    require(
        not differences,
        f"{len(differences)} replay differences (first ten):\n" + "\n".join(differences[:10]),
    )


def test_every_function_covered() -> None:
    """Given the stream, then both precisions cover the table and R count equals END."""
    rows, end_count = load_rows()
    require(len(rows) == end_count, f"R count {len(rows)} differs from END {end_count}")
    for precision in ("f64", "f32"):
        seen = {row.function for row in rows if row.precision == precision}
        require(seen == set(FUNCTIONS), f"{precision}: missing functions {set(FUNCTIONS) - seen}")
        for name, (function, _) in FUNCTIONS.items():
            require(function is getattr(stats, name), name)
            require(callable(getattr(stats, name + "_f32")), name)


def test_results_environment_required() -> None:
    """Given no results variable, when loading rows, then fail and name the variable."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_PHYS_STATS_RESULTS", None)
        try:
            load_rows()
        except AssertionError as error:
            require("RICEMATH_PHYS_STATS_RESULTS" in str(error), str(error))
        else:
            message = "Missing RICEMATH_PHYS_STATS_RESULTS did not fail"
            raise AssertionError(message)
