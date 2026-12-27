# Copyright 2026 Kevin J. Rice
"""Per-call exceptions copied from caller-owned C error details."""

from ._native import LIB, ErrorDetail


class PhysStatsError(Exception):
    """A C status with its field, reason, position and optional numeric details."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Copy detail storage so future calls cannot change this exception."""
        self.status: int = status
        self.kind: int = LIB.rm_physstats_error_kind(status)
        self.kind_name: str = LIB.rm_physstats_error_kind_name(status).decode()
        self.name: str
        self.reason: str
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position: int | None = (status >> 8) - 1 if status >> 8 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value"),
        ):
            if detail.set & (1 << bit):
                setattr(self, field, getattr(detail, field))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(PhysStatsError, ValueError):
    """A core argument is outside its domain."""


class NoValueError(PhysStatsError, ArithmeticError):
    """The numerical computation has no representable result."""


class NullPointerError(PhysStatsError):
    """A required C pointer is null."""


class PanicError(PhysStatsError, ArithmeticError):
    """The C boundary caught a Rust panic."""


class UnknownError(PhysStatsError):
    """The C boundary returned an unrecognized core error."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the status-specific exception, or return on success."""
    if code:
        classes = {
            1: InvalidInputError,
            2: NoValueError,
            3: NullPointerError,
            4: PanicError,
            5: UnknownError,
        }
        raise classes.get(code & 255, UnknownError)(code, detail)
