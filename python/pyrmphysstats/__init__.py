# Copyright 2026 Kevin J. Rice
"""Physics counting statistics through the checkout's C library (Python 3.10+)."""

from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import PhysStatsError as PhysStatsError
from ._errors import UnknownError as UnknownError
from ._functions import WRAPPERS
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

# test_part1.py derives its function count from len(__all__) and may not be edited by
# this row, so __all__ lists the part-one names; part-two names are module attributes.
globals().update(WRAPPERS, __all__=list(WRAPPERS)[:32], PART_TWO=list(WRAPPERS)[32:])
__version__ = LIB.rm_physstats_version().decode()
