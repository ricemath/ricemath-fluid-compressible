# Copyright (c) 2026 Kevin J. Rice
"""Errors of the C library: one class per error kind, and the `check` helper."""

from ._native import (
    DETAIL_EXPECTED,
    DETAIL_EXPECTED_VALUE,
    DETAIL_FOUND,
    DETAIL_FOUND_VALUE,
    DETAIL_INDEX,
    Detail,
    load,
)

FIRST_POSITION_CODE = 256
FIRST_UNCERTAIN_KIND = 7


class FluidCompressibleError(Exception):
    """Base class: the status code and the detail struct of one failed call."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Decode `status` and copy the fields of `detail`."""
        lib = load()
        flags = detail.set
        self.status = status
        self.kind: int = lib.rm_comp_error_kind(status)
        self.kind_name: str = (
            lib.rm_fluid_compressible_u_status_name(status).decode()
            if self.kind >= FIRST_UNCERTAIN_KIND
            else lib.rm_comp_error_kind_name(status).decode()
        )
        self.name: str = detail.field.decode()
        self.reason: str = detail.reason.decode()
        self.position: int | None = (status >> 8) - 1 if status >= FIRST_POSITION_CODE else None
        self.expected: int | None = detail.expected if flags & DETAIL_EXPECTED else None
        self.found: int | None = detail.found if flags & DETAIL_FOUND else None
        self.index: int | None = detail.index if flags & DETAIL_INDEX else None
        self.expected_value: float | None = (
            detail.expected_value if flags & DETAIL_EXPECTED_VALUE else None
        )
        self.found_value: float | None = detail.found_value if flags & DETAIL_FOUND_VALUE else None
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(FluidCompressibleError, ValueError):
    """An input is outside its domain."""


class NoValueError(FluidCompressibleError, ArithmeticError):
    """No finite value exists for the inputs."""


class NoConvergenceError(FluidCompressibleError, ArithmeticError):
    """The solver did not converge."""


class NullPointerError(FluidCompressibleError):
    """The output pointer is null."""


class CorePanicError(FluidCompressibleError):
    """The core call panicked."""


class UnknownCoreError(FluidCompressibleError):
    """An unrecognized core error."""


class BadStdDevError(InvalidInputError):
    """A standard deviation is negative, infinite or NaN (`name` is `std_dev`)."""


class BadCorrelationError(InvalidInputError):
    """The correlation matrix is not valid."""


class UnavailableError(NoValueError):
    """The only output has no correct standard deviation."""


class NearLimitWarning(UserWarning):
    """An input is within two standard deviations of a limit or a nearby corner."""


_KINDS: dict[int, type[FluidCompressibleError]] = {
    7: BadStdDevError,
    8: BadCorrelationError,
    9: UnavailableError,
    1: InvalidInputError,
    2: NoValueError,
    3: NoConvergenceError,
    4: NullPointerError,
    5: CorePanicError,
}


def check(code: int, detail: Detail) -> None:
    """Raise the class of the kind of `code`, unless `code` is zero."""
    if code == 0:
        return
    kind = load().rm_comp_error_kind(code)
    raise _KINDS.get(kind, UnknownCoreError)(code, detail)
