# Copyright 2026 Kevin J. Rice
"""Four threads run the replay rows; the free-threaded build keeps the interpreter lock off."""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from .test_replay import load_rows, require
from .test_threads import outcome

THREADS = 4
IMPORT_CODE = (
    "import sys\n"
    "check = getattr(sys, '_is_gil_enabled', None)\n"
    "before = check is not None and not check()\n"
    "import pyrmathphysstats\n"
    "assert not before or not sys._is_gil_enabled(), 'the import turned the lock on'\n"
)


def test_four_threads_equal_one_thread_bits() -> None:
    """Given 4 threads, when each runs every replay row, then each result has the serial bits."""
    rows, count = load_rows()
    require(len(rows) == count and count > 0, "Incomplete native replay stream")
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as executor:
        runs = list(executor.map(lambda _: [outcome(row) for row in rows], range(THREADS)))
    for run in runs:
        require(run == serial, "A thread result differs from the single-thread run")


def test_import_keeps_the_gil_state() -> None:
    """Given the lock is off before the import, when the package loads, then it is still off."""
    env = {**os.environ, "PYTHONPATH": os.pathsep.join(sys.path)}
    # The command is this interpreter and a fixed program text; no input from outside reaches it.
    done = subprocess.run(  # noqa: S603
        [sys.executable, "-c", IMPORT_CODE],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    require(done.returncode == 0, done.stderr)
