# Copyright 2026 Kevin J. Rice
"""Check that the import of the compiled module does not turn the GIL on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from .gil_probe import compare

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
    assert compare(**pair, free_threaded=FREE_THREADED) == []
    if FREE_THREADED:
        assert seen == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given a changed pair or a lock on a free-threaded Python, then compare names the fault."""
    assert compare(before=True, after=True, free_threaded=False) == []
    assert compare(before=False, after=False, free_threaded=True) == []
    assert "changed the GIL" in compare(before=False, after=True, free_threaded=False)[0]
    assert "free-threaded" in compare(before=True, after=True, free_threaded=True)[0]
    assert len(compare(before=False, after=True, free_threaded=True)) == 2
