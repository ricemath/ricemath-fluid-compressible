# Copyright (c) 2026 Kevin J. Rice
"""Conical shocks, shock polars, reflected shocks and vibrational gas (X28).

Every function has an `_f32` twin. The compiled pyo3 module does the call when it imports,
else the ctypes layer over the C library; `_backend` names the layer. Angles are in radians.
A core error raises the same error class as the other functions of the package.
"""

import ctypes
import functools
from typing import NamedTuple

from . import _errors
from ._native import Detail, load

try:
    from . import _native_pyo3 as _pyo3
except ImportError:
    _pyo3 = None

_backend = "ctypes" if _pyo3 is None else "pyo3"


class ConeFlow(NamedTuple):
    """Cone angle, surface Mach number and surface pressure ratio p_cone / p1."""

    cone_angle: float
    surface_mach: float
    surface_pressure_ratio: float


class RegularReflection(NamedTuple):
    """Regular reflection of an oblique shock; `pressure_ratio` is p3 / p1."""

    deflection: float
    intermediate_mach: float
    reflected_wave_angle: float
    wall_angle: float
    downstream_mach: float
    pressure_ratio: float


class VibrationalShock(NamedTuple):
    """Ratios across a normal shock in a thermally perfect gas."""

    pressure_ratio: float
    density_ratio: float
    temperature_ratio: float


# Number of each function in the pyo3 dispatcher, float argument count, branch, result count.
_SPECS: dict[str, tuple[int, int, bool, int]] = {
    "conical_shock_flow_taylor_maccoll": (0, 3, False, 3),
    "conical_shock_max_cone_angle_taylor_maccoll": (1, 2, False, 1),
    "conical_shock_wave_angle_taylor_maccoll": (2, 3, True, 1),
    "shock_polar_velocity": (3, 3, False, 2),
    "shock_polar_pressure": (4, 3, False, 2),
    "oblique_shock_regular_reflection": (5, 3, True, 6),
    "end_wall_reflected_shock_pressure_ratio": (6, 2, False, 1),
    "vibrational_gamma": (7, 3, False, 1),
    "vibrational_isentropic_mach": (8, 4, False, 1),
    "vibrational_isentropic_pressure_ratio": (9, 4, False, 1),
    "vibrational_normal_shock": (10, 4, False, 3),
}


@functools.cache
def _native(cname: str, floats: int, coded: bool, single: bool):  # noqa: ANN202, FBT001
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


def _ctypes_call(name: str, args: tuple[float, ...], *, single: bool) -> list[float]:
    _, floats, coded, count = _SPECS[name]
    suffix = "_f32" if single else ""
    function = _native(f"rm_comp_{name}{suffix}", floats, coded, single)
    out = ((ctypes.c_float if single else ctypes.c_double) * count)()
    detail = Detail()
    _errors.check(function(*args, out, ctypes.byref(detail)), detail)
    return list(out)


def _call(name: str, *args: float, single: bool) -> list[float]:
    if _pyo3 is None:
        return _ctypes_call(name, args, single=single)
    number, floats, coded, _ = _SPECS[name]
    branch = int(args[floats]) if coded else 0
    return _pyo3._x28(number, list(args[:floats]), branch, single)  # noqa: SLF001


def conical_shock_flow_taylor_maccoll(gamma: float, mach: float, beta: float) -> ConeFlow:
    """Cone flow behind the conical shock of wave angle `beta`."""
    return ConeFlow(*_call("conical_shock_flow_taylor_maccoll", gamma, mach, beta, single=False))


def conical_shock_flow_taylor_maccoll_f32(gamma: float, mach: float, beta: float) -> ConeFlow:
    """`conical_shock_flow_taylor_maccoll` in f32."""
    return ConeFlow(*_call("conical_shock_flow_taylor_maccoll", gamma, mach, beta, single=True))


def conical_shock_max_cone_angle_taylor_maccoll(gamma: float, mach: float) -> float:
    """Largest cone angle with an attached shock."""
    name = "conical_shock_max_cone_angle_taylor_maccoll"
    return _call(name, gamma, mach, single=False)[0]


def conical_shock_max_cone_angle_taylor_maccoll_f32(gamma: float, mach: float) -> float:
    """`conical_shock_max_cone_angle_taylor_maccoll` in f32."""
    name = "conical_shock_max_cone_angle_taylor_maccoll"
    return _call(name, gamma, mach, single=True)[0]


def conical_shock_wave_angle_taylor_maccoll(
    gamma: float, mach: float, theta: float, branch: int
) -> float:
    """Wave angle for the cone angle `theta`; `branch` is 0 (weak) or 1 (strong)."""
    name = "conical_shock_wave_angle_taylor_maccoll"
    return _call(name, gamma, mach, theta, branch, single=False)[0]


def conical_shock_wave_angle_taylor_maccoll_f32(
    gamma: float, mach: float, theta: float, branch: int
) -> float:
    """`conical_shock_wave_angle_taylor_maccoll` in f32."""
    name = "conical_shock_wave_angle_taylor_maccoll"
    return _call(name, gamma, mach, theta, branch, single=True)[0]


def shock_polar_velocity(gamma: float, mach: float, beta: float) -> tuple[float, float]:
    """Point (u/V1, v/V1) of the shock polar."""
    u, v = _call("shock_polar_velocity", gamma, mach, beta, single=False)
    return u, v


def shock_polar_velocity_f32(gamma: float, mach: float, beta: float) -> tuple[float, float]:
    """`shock_polar_velocity` in f32."""
    u, v = _call("shock_polar_velocity", gamma, mach, beta, single=True)
    return u, v


def shock_polar_pressure(gamma: float, mach: float, beta: float) -> tuple[float, float]:
    """Point (deflection, p2/p1) of the shock polar."""
    deflection, ratio = _call("shock_polar_pressure", gamma, mach, beta, single=False)
    return deflection, ratio


def shock_polar_pressure_f32(gamma: float, mach: float, beta: float) -> tuple[float, float]:
    """`shock_polar_pressure` in f32."""
    deflection, ratio = _call("shock_polar_pressure", gamma, mach, beta, single=True)
    return deflection, ratio


def oblique_shock_regular_reflection(
    gamma: float, mach: float, beta: float, branch: int
) -> RegularReflection:
    """Regular reflection of the incident shock of wave angle `beta` from a wall."""
    name = "oblique_shock_regular_reflection"
    return RegularReflection(*_call(name, gamma, mach, beta, branch, single=False))


def oblique_shock_regular_reflection_f32(
    gamma: float, mach: float, beta: float, branch: int
) -> RegularReflection:
    """`oblique_shock_regular_reflection` in f32."""
    name = "oblique_shock_regular_reflection"
    return RegularReflection(*_call(name, gamma, mach, beta, branch, single=True))


def end_wall_reflected_shock_pressure_ratio(gamma: float, mach: float) -> float:
    """Ratio p5 / p2 behind the shock reflected from an end wall."""
    return _call("end_wall_reflected_shock_pressure_ratio", gamma, mach, single=False)[0]


def end_wall_reflected_shock_pressure_ratio_f32(gamma: float, mach: float) -> float:
    """`end_wall_reflected_shock_pressure_ratio` in f32."""
    return _call("end_wall_reflected_shock_pressure_ratio", gamma, mach, single=True)[0]


def vibrational_gamma(gamma: float, theta_v: float, temperature: float) -> float:
    """Ratio of specific heats at `temperature`."""
    return _call("vibrational_gamma", gamma, theta_v, temperature, single=False)[0]


def vibrational_gamma_f32(gamma: float, theta_v: float, temperature: float) -> float:
    """`vibrational_gamma` in f32."""
    return _call("vibrational_gamma", gamma, theta_v, temperature, single=True)[0]


def vibrational_isentropic_mach(
    gamma: float, theta_v: float, total_temperature: float, temperature: float
) -> float:
    """Mach number of the isentropic flow at `temperature`."""
    name = "vibrational_isentropic_mach"
    return _call(name, gamma, theta_v, total_temperature, temperature, single=False)[0]


def vibrational_isentropic_mach_f32(
    gamma: float, theta_v: float, total_temperature: float, temperature: float
) -> float:
    """`vibrational_isentropic_mach` in f32."""
    name = "vibrational_isentropic_mach"
    return _call(name, gamma, theta_v, total_temperature, temperature, single=True)[0]


def vibrational_isentropic_pressure_ratio(
    gamma: float, theta_v: float, total_temperature: float, temperature: float
) -> float:
    """Ratio p / p0 of the isentropic flow at `temperature`."""
    name = "vibrational_isentropic_pressure_ratio"
    return _call(name, gamma, theta_v, total_temperature, temperature, single=False)[0]


def vibrational_isentropic_pressure_ratio_f32(
    gamma: float, theta_v: float, total_temperature: float, temperature: float
) -> float:
    """`vibrational_isentropic_pressure_ratio` in f32."""
    name = "vibrational_isentropic_pressure_ratio"
    return _call(name, gamma, theta_v, total_temperature, temperature, single=True)[0]


def vibrational_normal_shock(
    gamma: float, theta_v: float, mach: float, temperature: float
) -> VibrationalShock:
    """Normal shock in a thermally perfect gas."""
    name = "vibrational_normal_shock"
    return VibrationalShock(*_call(name, gamma, theta_v, mach, temperature, single=False))


def vibrational_normal_shock_f32(
    gamma: float, theta_v: float, mach: float, temperature: float
) -> VibrationalShock:
    """`vibrational_normal_shock` in f32."""
    name = "vibrational_normal_shock"
    return VibrationalShock(*_call(name, gamma, theta_v, mach, temperature, single=True))


__all__ = ["ConeFlow", "RegularReflection", "VibrationalShock"]
__all__ += [f"{name}{suffix}" for name in _SPECS for suffix in ("", "_f32")]
