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
from collections.abc import Callable
from typing import Any, NamedTuple

from . import _errors
from ._native import Detail, load

try:
    _pyo3 = importlib.import_module("._native_pyo3", __package__)
except ImportError:
    _pyo3 = None

_backend = "ctypes" if _pyo3 is None else "pyo3"


class ConeFlow(NamedTuple):
    """Cone angle, surface Mach number and surface pressure ratio p_cone / p1."""

    cone_angle: float  # noqa: V107
    surface_mach: float  # noqa: V107
    surface_pressure_ratio: float  # noqa: V107


class RegularReflection(NamedTuple):
    """Regular reflection of an oblique shock; `pressure_ratio` is p3 / p1."""

    deflection: float  # noqa: V107
    intermediate_mach: float  # noqa: V107
    reflected_wave_angle: float  # noqa: V107
    wall_angle: float  # noqa: V107
    downstream_mach: float  # noqa: V107
    pressure_ratio: float  # noqa: V107


class VibrationalShock(NamedTuple):
    """Ratios across a normal shock in a thermally perfect gas."""

    pressure_ratio: float  # noqa: V107
    density_ratio: float  # noqa: V107
    temperature_ratio: float  # noqa: V107


_Scalar = Callable[..., float]
_Pair = Callable[..., tuple[float, float]]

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
    "vibrational_normal_shock": (
        10,
        "gamma theta_v mach temperature",
        False,
        VibrationalShock,
    ),
}


@functools.cache
def _native(cname: str, floats: int, *, coded: bool, single: bool) -> Callable[..., int]:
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


def _call(name: str, values: tuple[float, ...], *, single: bool) -> object:
    number, names, coded, result = _SPECS[name]
    floats = len(names.split())
    count = result if isinstance(result, int) else len(result._fields)
    if _pyo3 is None:
        cname = f"rm_comp_{name}{'_f32' if single else ''}"
        out = ((ctypes.c_float if single else ctypes.c_double) * count)()
        detail = Detail()
        native = _native(cname, floats, coded=coded, single=single)
        _errors.check(native(*values, out, ctypes.byref(detail)), detail)
    else:
        branch = int(values[floats]) if coded else 0
        out = vars(_pyo3)["_x28"](number, list(values[:floats]), branch, single)
    if isinstance(result, int):
        return out[0] if result == 1 else tuple(out)
    return result(*out)


def _make(name: str, *, single: bool) -> Callable[..., Any]:
    _, names, coded, _ = _SPECS[name]
    signature = inspect.Signature(
        [
            inspect.Parameter(param, inspect.Parameter.POSITIONAL_OR_KEYWORD)
            for param in names.split() + ["branch"] * coded
        ]
    )
    full = f"{name}_f32" if single else name

    def function(*args: float, **kwargs: float) -> object:
        return _call(name, signature.bind(*args, **kwargs).args, single=single)

    described = {
        "__name__": full,
        "__qualname__": full,
        "__signature__": signature,
        "__doc__": f"Call `rm_comp_{full}`; a non-zero status raises its error.",
    }
    for attribute, value in described.items():
        setattr(function, attribute, value)
    return function


def _pair(name: str) -> tuple[Callable[..., Any], Callable[..., Any]]:
    """Return the `f64` function and its `_f32` twin."""
    return _make(name, single=False), _make(name, single=True)


conical_shock_flow_taylor_maccoll: Callable[..., ConeFlow]
conical_shock_flow_taylor_maccoll_f32: Callable[..., ConeFlow]
conical_shock_max_cone_angle_taylor_maccoll: _Scalar
conical_shock_max_cone_angle_taylor_maccoll_f32: _Scalar
conical_shock_wave_angle_taylor_maccoll: _Scalar
conical_shock_wave_angle_taylor_maccoll_f32: _Scalar
shock_polar_velocity: _Pair
shock_polar_velocity_f32: _Pair
shock_polar_pressure: _Pair
shock_polar_pressure_f32: _Pair
oblique_shock_regular_reflection: Callable[..., RegularReflection]
oblique_shock_regular_reflection_f32: Callable[..., RegularReflection]
end_wall_reflected_shock_pressure_ratio: _Scalar
end_wall_reflected_shock_pressure_ratio_f32: _Scalar
vibrational_gamma: _Scalar
vibrational_gamma_f32: _Scalar
vibrational_isentropic_mach: _Scalar
vibrational_isentropic_mach_f32: _Scalar
vibrational_isentropic_pressure_ratio: _Scalar
vibrational_isentropic_pressure_ratio_f32: _Scalar
vibrational_normal_shock: Callable[..., VibrationalShock]
vibrational_normal_shock_f32: Callable[..., VibrationalShock]

conical_shock_flow_taylor_maccoll, conical_shock_flow_taylor_maccoll_f32 = _pair(
    "conical_shock_flow_taylor_maccoll"
)
(
    conical_shock_max_cone_angle_taylor_maccoll,
    conical_shock_max_cone_angle_taylor_maccoll_f32,
) = _pair("conical_shock_max_cone_angle_taylor_maccoll")
conical_shock_wave_angle_taylor_maccoll, conical_shock_wave_angle_taylor_maccoll_f32 = (
    _pair("conical_shock_wave_angle_taylor_maccoll")
)
shock_polar_velocity, shock_polar_velocity_f32 = _pair("shock_polar_velocity")
shock_polar_pressure, shock_polar_pressure_f32 = _pair("shock_polar_pressure")
oblique_shock_regular_reflection, oblique_shock_regular_reflection_f32 = _pair(
    "oblique_shock_regular_reflection"
)
end_wall_reflected_shock_pressure_ratio, end_wall_reflected_shock_pressure_ratio_f32 = (
    _pair("end_wall_reflected_shock_pressure_ratio")
)
vibrational_gamma, vibrational_gamma_f32 = _pair("vibrational_gamma")
vibrational_isentropic_mach, vibrational_isentropic_mach_f32 = _pair(
    "vibrational_isentropic_mach"
)
vibrational_isentropic_pressure_ratio, vibrational_isentropic_pressure_ratio_f32 = (
    _pair("vibrational_isentropic_pressure_ratio")
)
vibrational_normal_shock, vibrational_normal_shock_f32 = _pair(
    "vibrational_normal_shock"
)

__all__ = [
    "ConeFlow",
    "RegularReflection",
    "VibrationalShock",
    "conical_shock_flow_taylor_maccoll",
    "conical_shock_flow_taylor_maccoll_f32",
    "conical_shock_max_cone_angle_taylor_maccoll",
    "conical_shock_max_cone_angle_taylor_maccoll_f32",
    "conical_shock_wave_angle_taylor_maccoll",
    "conical_shock_wave_angle_taylor_maccoll_f32",
    "end_wall_reflected_shock_pressure_ratio",
    "end_wall_reflected_shock_pressure_ratio_f32",
    "oblique_shock_regular_reflection",
    "oblique_shock_regular_reflection_f32",
    "shock_polar_pressure",
    "shock_polar_pressure_f32",
    "shock_polar_velocity",
    "shock_polar_velocity_f32",
    "vibrational_gamma",
    "vibrational_gamma_f32",
    "vibrational_isentropic_mach",
    "vibrational_isentropic_mach_f32",
    "vibrational_isentropic_pressure_ratio",
    "vibrational_isentropic_pressure_ratio_f32",
    "vibrational_normal_shock",
    "vibrational_normal_shock_f32",
]
