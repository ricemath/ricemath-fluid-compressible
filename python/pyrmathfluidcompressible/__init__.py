# Copyright (c) 2026 Kevin J. Rice
"""Compressible gas flow over the Rust core: the compiled pyo3 module, else the ctypes layer.

When `pyrmathfluidcompressible._native_pyo3` (the compiled pyo3 module of the wheel) imports, the
functions, `Regime` and the error classes come from it. When it cannot be imported, the package
uses the ctypes layer over the C library. `_backend` names the layer in use: "pyo3" or
"ctypes". Both layers have the same public names, signatures and error classes.
"""

from importlib.metadata import version

from . import _errors
from ._functions import FUNCTIONS
from ._functions import Regime as _CtypesRegime
from ._native import LibraryNotFoundError, load

try:
    from . import _native_pyo3 as _pyo3
except ImportError:
    _pyo3 = None

_ERROR_NAMES = (
    "BadCorrelationError",
    "BadStdDevError",
    "CorePanicError",
    "FluidCompressibleError",
    "InvalidInputError",
    "NoConvergenceError",
    "NearLimitWarning",
    "NoValueError",
    "NullPointerError",
    "UnavailableError",
    "UnknownCoreError",
)

if _pyo3 is not None:
    _backend = "pyo3"
    _source = vars(_pyo3)
else:
    _backend = "ctypes"
    _source = {**vars(_errors), **FUNCTIONS, "Regime": _CtypesRegime}

globals().update({name: _source[name] for name in (*_ERROR_NAMES, "Regime", *FUNCTIONS)})
BadCorrelationError = _source["BadCorrelationError"]
BadStdDevError = _source["BadStdDevError"]
NearLimitWarning = _source["NearLimitWarning"]
UnavailableError = _source["UnavailableError"]
CorePanicError = _source["CorePanicError"]
FluidCompressibleError = _source["FluidCompressibleError"]
InvalidInputError = _source["InvalidInputError"]
NoConvergenceError = _source["NoConvergenceError"]
NoValueError = _source["NoValueError"]
NullPointerError = _source["NullPointerError"]
UnknownCoreError = _source["UnknownCoreError"]
Regime = _source["Regime"]


def _core_version() -> str:
    """Version of the core: from the C library, else from the installed distribution."""
    try:
        return load().rm_comp_version().decode()
    except (LibraryNotFoundError, OSError):
        if _pyo3 is None:
            raise
        return version("pyrmathfluidcompressible")


__version__ = _core_version()
__all__ = [
    "BadCorrelationError",
    "BadStdDevError",
    "CorePanicError",
    "FluidCompressibleError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "Regime",
    "UnavailableError",
    "UnknownCoreError",
]
__all__ += list(FUNCTIONS)  # the 50 functions of the table and their `_f32` twins

from ._number_forms import _install as _install_number_forms

_install_number_forms(globals(), '')
