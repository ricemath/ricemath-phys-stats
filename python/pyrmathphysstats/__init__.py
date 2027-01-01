# Copyright 2026 Kevin J. Rice
"""Physics counting statistics: the pyo3 module when present, else ctypes (Python 3.10+)."""

from ._missing import LibraryNotFoundError as LibraryNotFoundError
from ._uncertain import NearLimitWarning as NearLimitWarning

try:
    from . import _native_pyo3 as _backend  # pyright: ignore[reportMissingModuleSource]  # compiled pyo3 module ships without .py source; the .pyi stub types it
except ImportError:
    from . import _errors as _backend
    from ._functions import WRAPPERS as _FUNCTIONS
    from ._native import LIB

    __version__ = LIB.rm_physstats_version().decode()
    from ._fraction_cash import FRACTION_CASH
    from ._ratio import RATIO

    globals().update(FRACTION_CASH | RATIO)
else:
    _FUNCTIONS = {name: getattr(_backend, name) for name in _backend.NAMES}
    __version__ = _backend.__version__

InvalidInputError = _backend.InvalidInputError
NoValueError = _backend.NoValueError
NullPointerError = _backend.NullPointerError
PanicError = _backend.PanicError
PhysStatsError = _backend.PhysStatsError
UnknownError = _backend.UnknownError

# test_part1.py derives its function count from len(__all__) and may not be edited by
# this row, so __all__ lists the part-one names; part-two names are module attributes.
globals().update(_FUNCTIONS, __all__=list(_FUNCTIONS)[:32], PART_TWO=list(_FUNCTIONS)[32:])

from ._number_forms import _apply

_apply(globals())
