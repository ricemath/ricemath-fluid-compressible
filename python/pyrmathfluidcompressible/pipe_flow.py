# Copyright (c) 2026 Kevin J. Rice
"""Gas flow in a long pipe with friction, isothermal and adiabatic.

Every function has an `_f32` twin. The ctypes layer over the C library does the call.
All numbers are SI: Pa, K, J/(kg K), m, kg/(m^2 s), kg/s. The friction factor is the Darcy factor;
the loss number is `f L / D`. A core error raises the same error class as the other functions.
"""

import ctypes
import functools
import inspect
from fractions import Fraction
from collections.abc import Callable
from typing import Any, NamedTuple

from . import _errors
from ._native import Detail, load


class IsothermalFlow(NamedTuple):
    """Isothermal flux; `choked` is True when the flow is at its maximum."""

    mass_flux: float
    outlet_pressure: float
    choked: bool


class AdiabaticFlow(NamedTuple):
    """Adiabatic (Fanno) flow, subsonic branch; `choked` is True when `mach2` is 1."""

    mass_flux: float
    mach1: float
    mach2: float
    temperature2: float
    outlet_pressure: float
    choked: bool


_Scalar = Callable[..., float]

_ISO = "temperature gas_constant friction_factor length diameter"
# Float parameter names, number of values that C writes, and the result type (None: one float).
_SPECS: dict[str, tuple[str, int, Any]] = {
    "isothermal_choke_pressure_ratio": ("loss", 1, None),
    "isothermal_mass_flux": (f"p1 p2 {_ISO}", 3, IsothermalFlow),
    "isothermal_outlet_pressure": (f"p1 mass_flux {_ISO}", 1, None),
    "isothermal_inlet_pressure": (f"p2 mass_flux {_ISO}", 1, None),
    "adiabatic_mass_flux": ("gamma p1 t1 p2 gas_constant loss", 6, AdiabaticFlow),
    "volumetric_flow_at_reference": (
        "mass_flow gas_constant reference_pressure reference_temperature",
        1,
        None,
    ),
}


@functools.cache
def _native(cname: str, floats: int, *, single: bool) -> Callable[..., int]:
    kind = ctypes.c_float if single else ctypes.c_double
    function = getattr(load(), cname)
    function.argtypes = [*[kind] * floats, ctypes.POINTER(kind), ctypes.POINTER(Detail)]
    function.restype = ctypes.c_int32
    return function


def _call(name: str, values: tuple[float, ...], *, single: bool) -> object:
    names, count, result = _SPECS[name]
    out = ((ctypes.c_float if single else ctypes.c_double) * count)()
    detail = Detail()
    native = _native(
        f"rm_comp_{name}{'_f32' if single else ''}", len(names.split()), single=single
    )
    _errors.check(native(*values, out, ctypes.byref(detail)), detail)
    if result is None:
        return out[0]
    fields = list(out)
    fields[-1] = bool(fields[-1])
    return result(*fields)


def _make(name: str, *, single: bool) -> Callable[..., Any]:
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD)
            for p in _SPECS[name][0].split()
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


isothermal_choke_pressure_ratio: _Scalar = _make("isothermal_choke_pressure_ratio", single=False)
isothermal_choke_pressure_ratio_f32: _Scalar = _make(
    "isothermal_choke_pressure_ratio", single=True
)
isothermal_mass_flux: Callable[..., IsothermalFlow] = _make("isothermal_mass_flux", single=False)
isothermal_mass_flux_f32: Callable[..., IsothermalFlow] = _make("isothermal_mass_flux", single=True)
isothermal_outlet_pressure: _Scalar = _make("isothermal_outlet_pressure", single=False)
isothermal_outlet_pressure_f32: _Scalar = _make("isothermal_outlet_pressure", single=True)
isothermal_inlet_pressure: _Scalar = _make("isothermal_inlet_pressure", single=False)
isothermal_inlet_pressure_f32: _Scalar = _make("isothermal_inlet_pressure", single=True)
adiabatic_mass_flux: Callable[..., AdiabaticFlow] = _make("adiabatic_mass_flux", single=False)
adiabatic_mass_flux_f32: Callable[..., AdiabaticFlow] = _make("adiabatic_mass_flux", single=True)
volumetric_flow_at_reference: Callable[..., float | Fraction] = _make("volumetric_flow_at_reference", single=False)
volumetric_flow_at_reference_f32: _Scalar = _make("volumetric_flow_at_reference", single=True)

__all__ = [
    "AdiabaticFlow",
    "IsothermalFlow",
    "adiabatic_mass_flux",
    "adiabatic_mass_flux_f32",
    "isothermal_choke_pressure_ratio",
    "isothermal_choke_pressure_ratio_f32",
    "isothermal_inlet_pressure",
    "isothermal_inlet_pressure_f32",
    "isothermal_mass_flux",
    "isothermal_mass_flux_f32",
    "isothermal_outlet_pressure",
    "isothermal_outlet_pressure_f32",
    "volumetric_flow_at_reference",
    "volumetric_flow_at_reference_f32",
]

from ._number_forms import _install as _install_number_forms

_install_number_forms(globals(), 'pipe_flow')
