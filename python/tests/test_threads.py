# Copyright 2026 Kevin J. Rice
"""Compare concurrent calls with serial calls for every native replay record."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_phys_stats as stats

from .test_replay import FUNCTIONS, ReplayRow, load_rows, require

MAX_SECONDS = 20


def outcome(row: ReplayRow) -> tuple[object, ...]:
    """Capture exact value bits or the exception class, status and argument name."""
    function, _ = FUNCTIONS[row.function]
    if row.precision == "f32":
        function = getattr(stats, row.function + "_f32")
    try:
        result = function(*row.args)
    except stats.PhysStatsError as error:
        return type(error), error.status, error.name
    values = result if isinstance(result, tuple) else (result,)
    return tuple(struct.pack(">d", float(value)) for value in values)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when all R calls run four times, then match serial in 20 s."""
    started = monotonic()
    rows, count = load_rows()
    require(len(rows) == count and count > 0, "Incomplete native replay stream")
    for precision in ("f64", "f32"):
        seen = {row.function for row in rows if row.precision == precision}
        require(seen == set(FUNCTIONS), f"Incomplete {precision} function coverage")
    serial = [outcome(row) for row in rows]
    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the interpreter lock while calling the C library.
    with ThreadPoolExecutor(max_workers=8) as executor:
        concurrent = list(executor.map(outcome, rows * 4))
    require(concurrent == serial * 4, "Concurrent values or errors differ from serial calls")
    require(monotonic() - started < MAX_SECONDS, "Thread replay exceeded 20 seconds")
