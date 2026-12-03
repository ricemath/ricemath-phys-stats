# Copyright 2026 Kevin J. Rice
"""Physics counting statistics through the checkout's C library (Python 3.10+)."""

from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import PhysStatsError as PhysStatsError
from ._errors import UnknownError as UnknownError
from ._functions import FUNCTIONS
from ._functions import __all__ as __all__
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

globals().update(FUNCTIONS)
__version__ = LIB.rm_physstats_version().decode()
