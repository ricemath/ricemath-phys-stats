# Copyright 2026 Kevin J. Rice
"""Read the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return the state of the GIL; a Python with no such function always has the lock."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def compare(*, before: bool, after: bool, free_threaded: bool) -> list[str]:
    """Return the faults of a pair of values: the import must not turn the lock on."""
    out = []
    if before != after:
        out.append(f"the import changed the GIL from {before} to {after}")
    if free_threaded and (before or after):
        out.append("a free-threaded Python has the GIL on")
    return out


def main() -> None:
    """Print the two values as JSON."""
    before = gil_enabled()
    importlib.import_module("pyrmathphysstats")
    sys.stdout.write(json.dumps({"before": before, "after": gil_enabled()}) + "\n")


if __name__ == "__main__":
    main()
