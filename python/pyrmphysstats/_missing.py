# Copyright 2026 Kevin J. Rice
"""The load error of the C library, importable without loading it."""


class LibraryNotFoundError(OSError):
    """The configured or checkout C library could not be loaded."""
