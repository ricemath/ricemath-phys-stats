# Copyright 2026 Kevin J. Rice
"""Check that the import of the compiled module does not turn the GIL on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from .gil_probe import compare
from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is the same."""
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    seen = json.loads(done.stdout)
    pair = {"before": seen["before"], "after": seen["after"]}
    require(compare(**pair, free_threaded=FREE_THREADED) == [], f"GIL pair {seen}")
    if FREE_THREADED:
        require(seen == {"before": False, "after": False}, f"GIL is on: {seen}")


def test_compare_finds_a_wrong_pair() -> None:
    """Given a changed pair or a lock on a free-threaded Python, then compare names the fault."""
    same = compare(before=True, after=True, free_threaded=False)
    require(same == [], "a steady lock is not a fault")
    free = compare(before=False, after=False, free_threaded=True)
    require(free == [], "a free-threaded Python with no lock is not a fault")
    changed = compare(before=False, after=True, free_threaded=False)
    require("changed the GIL" in changed[0], "a change of the lock is a fault")
    locked = compare(before=True, after=True, free_threaded=True)
    require("free-threaded" in locked[0], "a lock on a free-threaded Python is a fault")
    both = compare(before=False, after=True, free_threaded=True)
    require(len(both) == len(changed) + 1, "both faults are named")
