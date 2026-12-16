# Copyright (c) 2026 Kevin J. Rice
"""Conical shocks, shock polars, reflected shocks and vibrational gas (X28).

Every function has an `_f32` twin. The compiled pyo3 module does the call when it imports,
else the ctypes layer over the C library; `_backend` names the layer. Angles are in radians.
A core error raises the same error class as the other functions of the package.
"""

import ctypes
import functools
import importlib
import inspect
from collections import namedtuple
from collections.abc import Callable
from typing import Any

from . import _errors
from ._native import Detail, load

try:
    _pyo3 = importlib.import_module("._native_pyo3", __package__)
except ImportError:
    _pyo3 = None

_backend = "ctypes" if _pyo3 is None else "pyo3"

# Cone angle, surface Mach number and surface pressure ratio p_cone / p1.
ConeFlow = namedtuple("ConeFlow", "cone_angle surface_mach surface_pressure_ratio")
# Regular reflection of an oblique shock; `pressure_ratio` is p3 / p1.
RegularReflection = namedtuple(
    "RegularReflection",
    "deflection intermediate_mach reflected_wave_angle wall_angle downstream_mach pressure_ratio",
)
# Ratios across a normal shock in a thermally perfect gas.
VibrationalShock = namedtuple("VibrationalShock", "pressure_ratio density_ratio temperature_ratio")

_VIBRATIONAL = "gamma theta_v total_temperature temperature"

# Number of each function in the pyo3 dispatcher, float parameter names, whether an int `branch`
# follows them, and the result: 1 (a float), 2 (a tuple) or a named tuple.
_SPECS: dict[str, tuple[int, str, bool, Any]] = {
    "conical_shock_flow_taylor_maccoll": (0, "gamma mach beta", False, ConeFlow),
    "conical_shock_max_cone_angle_taylor_maccoll": (1, "gamma mach", False, 1),
    "conical_shock_wave_angle_taylor_maccoll": (2, "gamma mach theta", True, 1),
    "shock_polar_velocity": (3, "gamma mach beta", False, 2),
    "shock_polar_pressure": (4, "gamma mach beta", False, 2),
    "oblique_shock_regular_reflection": (5, "gamma mach beta", True, RegularReflection),
    "end_wall_reflected_shock_pressure_ratio": (6, "gamma mach", False, 1),
    "vibrational_gamma": (7, "gamma theta_v temperature", False, 1),
    "vibrational_isentropic_mach": (8, _VIBRATIONAL, False, 1),
    "vibrational_isentropic_pressure_ratio": (9, _VIBRATIONAL, False, 1),
    "vibrational_normal_shock": (10, "gamma theta_v mach temperature", False, VibrationalShock),
}


@functools.cache
def _native(cname: str, floats: int, coded: bool, single: bool):
    kind = ctypes.c_float if single else ctypes.c_double
    function = getattr(load(), cname)
    function.argtypes = [
        *[kind] * floats,
        *([ctypes.c_int32] if coded else []),
        ctypes.POINTER(kind),
        ctypes.POINTER(Detail),
    ]
    function.restype = ctypes.c_int32
    return function


def _make(name: str, *, single: bool) -> Callable[..., Any]:
    number, names, coded, result = _SPECS[name]
    floats = len(names.split())
    count = result if isinstance(result, int) else len(result._fields)
    suffix = "_f32" if single else ""
    signature = inspect.Signature(
        [
            inspect.Parameter(param, inspect.Parameter.POSITIONAL_OR_KEYWORD)
            for param in names.split() + ["branch"] * coded
        ]
    )

    def function(*args: float, **kwargs: float) -> Any:
        values = signature.bind(*args, **kwargs).args
        if _pyo3 is None:
            native = _native(f"rm_comp_{name}{suffix}", floats, coded, single)
            out = ((ctypes.c_float if single else ctypes.c_double) * count)()
            detail = Detail()
            _errors.check(native(*values, out, ctypes.byref(detail)), detail)
        else:
            branch = int(values[floats]) if coded else 0
            out = _pyo3._x28(number, list(values[:floats]), branch, single)
        if isinstance(result, int):
            return out[0] if result == 1 else tuple(out)
        return result(*out)

    described = {
        "__name__": f"{name}{suffix}",
        "__qualname__": f"{name}{suffix}",
        "__signature__": signature,
        "__doc__": f"Call `rm_comp_{name}{suffix}`; a non-zero status raises its error.",
    }
    for attribute, value in described.items():
        setattr(function, attribute, value)
    return function


_FUNCTIONS = {
    f"{name}{suffix}": _make(name, single=bool(suffix))
    for name in _SPECS
    for suffix in ("", "_f32")
}
globals().update(_FUNCTIONS)

__all__ = ["ConeFlow", "RegularReflection", "VibrationalShock"]
__all__ += list(_FUNCTIONS)
