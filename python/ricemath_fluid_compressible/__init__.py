# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes bindings of the ricemath-fluid-compressible C library."""

from ._errors import (
    CorePanicError,
    FluidCompressibleError,
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
    NullPointerError,
    UnknownCoreError,
)
from ._functions import FUNCTIONS, Regime
from ._native import LibraryNotFoundError, load

globals().update(FUNCTIONS)
__version__ = load().rm_comp_version().decode()
__all__ = [
    "CorePanicError",
    "FluidCompressibleError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "Regime",
    "UnknownCoreError",
]
__all__ += list(FUNCTIONS)  # the 50 functions of the table and their `_f32` twins
