# Copyright (c) 2026 Kevin J. Rice
"""Nozzle flow, compressor work and gas-pipeline formulas, over the C library (ctypes).

SI units. Every function has an `_f32` twin. A core error raises the error class of the other
functions of the package. The pipeline formula and the nozzle regime are names (text).
"""

import ctypes
import functools
import inspect
from fractions import Fraction
from collections.abc import Callable
from typing import Any

from . import _errors
from ._native import Detail, load

FORMULAS = (
    "weymouth",
    "panhandle_a",
    "panhandle_b",
    "spitzglass_high",
    "oliphant",
    "fritzsche",
    "muller",
    "igt",
)
REGIMES = ("subsonic", "shock_inside", "overexpanded", "design", "underexpanded")
_FIELDS = (
    "sg",
    "t_avg",
    "length",
    "diameter",
    "p1",
    "p2",
    "z_avg",
    "efficiency",
    "viscosity",
    "t_std",
    "p_std",
)
_DEFAULTS = {
    "z_avg": 1.0,
    "efficiency": 1.0,
    "viscosity": 1e-5,
    "t_std": 288.7,
    "p_std": 101325.0,
}


__all__ = [
    "FORMULAS",
    "REGIMES",
    "_discharge",
    "_discharge_f32",
    "compression_power",
    "compression_power_f32",
    "compression_power_mass",
    "compression_power_mass_f32",
    "isentropic_efficiency_from_polytropic",
    "isentropic_efficiency_from_polytropic_f32",
    "isentropic_t_rise_compression",
    "isentropic_t_rise_compression_f32",
    "isentropic_work_compression",
    "isentropic_work_compression_f32",
    "isothermal_work_compression",
    "isothermal_work_compression_f32",
    "nozzle_characteristic_velocity",
    "nozzle_characteristic_velocity_f32",
    "nozzle_choked_flow_parameter",
    "nozzle_choked_flow_parameter_f32",
    "nozzle_choked_mass_flow",
    "nozzle_choked_mass_flow_f32",
    "nozzle_critical_pressure_ratio",
    "nozzle_critical_pressure_ratio_f32",
    "nozzle_discharge_mass_flow",
    "nozzle_discharge_mass_flow_f32",
    "nozzle_mass_flow",
    "nozzle_mass_flow_f32",
    "nozzle_mass_flow_parameter",
    "nozzle_mass_flow_parameter_f32",
    "nozzle_pressure_ratios",
    "nozzle_pressure_ratios_f32",
    "nozzle_regime",
    "nozzle_regime_f32",
    "nozzle_shock_location",
    "nozzle_shock_location_f32",
    "nozzle_specific_impulse",
    "nozzle_specific_impulse_f32",
    "nozzle_throat_area_for_mass_flow",
    "nozzle_throat_area_for_mass_flow_f32",
    "nozzle_thrust",
    "nozzle_thrust_coefficient",
    "nozzle_thrust_coefficient_f32",
    "nozzle_thrust_f32",
    "pipeline_diameter",
    "pipeline_flow",
    "pipeline_flow_all",
    "pipeline_inlet_pressure",
    "pipeline_length",
    "pipeline_outlet_pressure",
    "polytropic_efficiency_from_exponent",
    "polytropic_efficiency_from_exponent_f32",
    "polytropic_efficiency_from_isentropic",
    "polytropic_efficiency_from_isentropic_f32",
    "polytropic_exponent",
    "polytropic_exponent_f32",
]


class _Input(ctypes.Structure):
    _fields_ = [(name, ctypes.c_double) for name in _FIELDS]


class _InputF32(ctypes.Structure):
    _fields_ = [(name, ctypes.c_float) for name in _FIELDS]


def _run(
    cname: str,
    args: tuple[float, ...],
    count: int,
    *,
    single: bool,
    kind: type[ctypes.c_float] | type[ctypes.c_double] | type[ctypes.c_int32] | None = None,
) -> list[float | int]:
    real = ctypes.c_float if single else ctypes.c_double
    kind = real if kind is None else kind
    function = getattr(load(), cname + ("_f32" if single else ""))
    out = (kind * count)()
    detail = Detail()
    function.argtypes = [
        *[real] * len(args),
        ctypes.POINTER(kind),
        ctypes.POINTER(Detail),
    ]
    function.restype = ctypes.c_int32
    _errors.check(function(*args, out, ctypes.byref(detail)), detail)
    return list(out)


def _simple(name: str, count: int = 1) -> tuple[Callable[..., Any], Callable[..., Any]]:
    def make(*, single: bool) -> Callable[..., Any]:
        def function(*args: float) -> float | tuple[float, ...]:
            out = _run(f"rm_comp_{name}", args, count, single=single)
            return out[0] if count == 1 else tuple(out)

        return function

    return make(single=False), make(single=True)


_Scalar = Callable[..., float]
_Tuple3 = Callable[..., tuple[float, float, float]]
_Tuple4 = Callable[..., tuple[float, float, float, float]]

nozzle_mass_flow_parameter: _Scalar
nozzle_mass_flow_parameter_f32: _Scalar
nozzle_choked_flow_parameter: _Scalar
nozzle_choked_flow_parameter_f32: _Scalar
nozzle_mass_flow: _Scalar
nozzle_mass_flow_f32: _Scalar
nozzle_choked_mass_flow: _Scalar
nozzle_choked_mass_flow_f32: _Scalar
nozzle_throat_area_for_mass_flow: _Scalar
nozzle_throat_area_for_mass_flow_f32: _Scalar
nozzle_critical_pressure_ratio: _Scalar
nozzle_critical_pressure_ratio_f32: _Scalar
nozzle_thrust_coefficient: _Scalar
nozzle_thrust_coefficient_f32: _Scalar
nozzle_thrust: _Scalar
nozzle_thrust_f32: _Scalar
nozzle_characteristic_velocity: _Scalar
nozzle_characteristic_velocity_f32: _Scalar
nozzle_specific_impulse: _Scalar
nozzle_specific_impulse_f32: _Scalar
nozzle_pressure_ratios: _Tuple3
nozzle_pressure_ratios_f32: _Tuple3
nozzle_shock_location: _Tuple4
nozzle_shock_location_f32: _Tuple4
_discharge: Callable[..., tuple[float, float]]
_discharge_f32: Callable[..., tuple[float, float]]
isothermal_work_compression: _Scalar
isothermal_work_compression_f32: _Scalar
isentropic_work_compression: _Scalar
isentropic_work_compression_f32: _Scalar
isentropic_t_rise_compression: _Scalar
isentropic_t_rise_compression_f32: _Scalar
polytropic_exponent: _Scalar
polytropic_exponent_f32: _Scalar
polytropic_efficiency_from_exponent: _Scalar
polytropic_efficiency_from_exponent_f32: _Scalar
isentropic_efficiency_from_polytropic: _Scalar
isentropic_efficiency_from_polytropic_f32: _Scalar
polytropic_efficiency_from_isentropic: _Scalar
polytropic_efficiency_from_isentropic_f32: _Scalar
compression_power: Callable[..., float | Fraction]
compression_power_f32: _Scalar
compression_power_mass: Callable[..., float | Fraction]
compression_power_mass_f32: _Scalar

(nozzle_mass_flow_parameter, nozzle_mass_flow_parameter_f32) = _simple("nozzle_mass_flow_parameter")
(nozzle_choked_flow_parameter, nozzle_choked_flow_parameter_f32) = _simple(
    "nozzle_choked_flow_parameter"
)
(nozzle_mass_flow, nozzle_mass_flow_f32) = _simple("nozzle_mass_flow")
(nozzle_choked_mass_flow, nozzle_choked_mass_flow_f32) = _simple("nozzle_choked_mass_flow")
(nozzle_throat_area_for_mass_flow, nozzle_throat_area_for_mass_flow_f32) = _simple(
    "nozzle_throat_area_for_mass_flow"
)
(nozzle_critical_pressure_ratio, nozzle_critical_pressure_ratio_f32) = _simple(
    "nozzle_critical_pressure_ratio"
)
(nozzle_thrust_coefficient, nozzle_thrust_coefficient_f32) = _simple("nozzle_thrust_coefficient")
(nozzle_thrust, nozzle_thrust_f32) = _simple("nozzle_thrust")
(nozzle_characteristic_velocity, nozzle_characteristic_velocity_f32) = _simple(
    "nozzle_characteristic_velocity"
)
(nozzle_specific_impulse, nozzle_specific_impulse_f32) = _simple("nozzle_specific_impulse")
(nozzle_pressure_ratios, nozzle_pressure_ratios_f32) = _simple("nozzle_pressure_ratios", 3)
(nozzle_shock_location, nozzle_shock_location_f32) = _simple("nozzle_shock_location", 4)
(_discharge, _discharge_f32) = _simple("nozzle_discharge_mass_flow", 2)
(isothermal_work_compression, isothermal_work_compression_f32) = _simple(
    "isothermal_work_compression"
)
(isentropic_work_compression, isentropic_work_compression_f32) = _simple(
    "isentropic_work_compression"
)
(isentropic_t_rise_compression, isentropic_t_rise_compression_f32) = _simple(
    "isentropic_t_rise_compression"
)
(polytropic_exponent, polytropic_exponent_f32) = _simple("polytropic_exponent")
(polytropic_efficiency_from_exponent, polytropic_efficiency_from_exponent_f32) = _simple(
    "polytropic_efficiency_from_exponent"
)
(isentropic_efficiency_from_polytropic, isentropic_efficiency_from_polytropic_f32) = _simple(
    "isentropic_efficiency_from_polytropic"
)
(polytropic_efficiency_from_isentropic, polytropic_efficiency_from_isentropic_f32) = _simple(
    "polytropic_efficiency_from_isentropic"
)
(compression_power, compression_power_f32) = _simple("compression_power")
(compression_power_mass, compression_power_mass_f32) = _simple("compression_power_mass")


def _discharge_flow(raw: Callable[..., Any], *args: float) -> tuple[float, bool]:
    """Return the mass flow in kg/s and whether the nozzle is choked."""
    flow, choked = raw(*args)
    return flow, choked == 1.0


def _make_discharge_flow() -> Callable[..., tuple[float, bool]]:
    signature = inspect.Signature(
        [
            inspect.Parameter(name, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for name in ("area", "p0", "t0", "back_pressure", "k", "r", "discharge_coefficient")
        ],
        return_annotation=tuple[float, bool],
    )

    def function(*args: float, **kwargs: float) -> tuple[float, bool]:
        return _discharge_flow(_discharge, *signature.bind(*args, **kwargs).args)

    described = {
        "__name__": "nozzle_discharge_mass_flow",
        "__qualname__": "nozzle_discharge_mass_flow",
        "__signature__": signature,
        "__annotations__": {
            **dict.fromkeys(signature.parameters, float),
            "return": tuple[float, bool],
        },
        "__doc__": "Return the mass flow in kg/s and whether the nozzle is choked.",
    }
    for attribute, value in described.items():
        setattr(function, attribute, value)
    return function


nozzle_discharge_mass_flow: Callable[..., tuple[float, bool]] = _make_discharge_flow()


nozzle_discharge_mass_flow_f32: Callable[..., tuple[float, bool]] = functools.partial(
    _discharge_flow, _discharge_f32
)


def nozzle_regime(
    area_ratio: float, back_pressure_ratio: float, k: float, *, single: bool = False
) -> str:
    """Return the regime name: one of `REGIMES`."""
    out = _run(
        "rm_comp_nozzle_regime",
        (area_ratio, back_pressure_ratio, k),
        1,
        single=single,
        kind=ctypes.c_int32,
    )
    return REGIMES[int(out[0])]


def nozzle_regime_f32(area_ratio: float, back_pressure_ratio: float, k: float) -> str:
    """Return the regime name (float32 inputs)."""
    return nozzle_regime(area_ratio, back_pressure_ratio, k, single=True)


def _struct(*, single: bool, values: dict[str, float]) -> _Input | _InputF32:
    full = _DEFAULTS | values
    unknown = set(full) - set(_FIELDS)
    if unknown or any(name not in full for name in _FIELDS):
        msg = f"the pipeline input needs {_FIELDS}; got {sorted(values)}"
        raise TypeError(msg)
    return (_InputF32 if single else _Input)(**full)


def _formula(name: str) -> int:
    try:
        return FORMULAS.index(name.lower())
    except ValueError:
        msg = f"formula must be one of {FORMULAS}"
        raise ValueError(msg) from None


def _pipeline(
    cname: str,
    formula: str | None,
    values: dict[str, float],
    output: tuple[tuple[float, ...], int],
    *,
    single: bool,
) -> list[float]:
    extra, count = output
    real = ctypes.c_float if single else ctypes.c_double
    function = getattr(load(), cname + ("_f32" if single else ""))
    struct = _InputF32 if single else _Input
    lead = [] if formula is None else [ctypes.c_int32]
    function.argtypes = [
        *lead,
        ctypes.POINTER(struct),
        *[real] * len(extra),
        ctypes.POINTER(real),
        ctypes.POINTER(Detail),
    ]
    function.restype = ctypes.c_int32
    out = (real * count)()
    detail = Detail()
    first = [] if formula is None else [_formula(formula)]
    code = function(
        *first,
        ctypes.byref(_struct(single=single, values=values)),
        *extra,
        out,
        ctypes.byref(detail),
    )
    _errors.check(code, detail)
    return list(out)


def pipeline_flow(formula: str, *, single: bool = False, **inputs: float) -> float:
    """Flow in m^3/s at standard conditions; `formula` is a name of `FORMULAS`.

    Inputs: sg, t_avg, length, diameter, p1, p2 and optionally z_avg, efficiency, viscosity,
    t_std, p_std (SI).
    """
    return _pipeline("rm_comp_pipeline_flow", formula, inputs, ((), 1), single=single)[0]


def pipeline_flow_all(*, single: bool = False, **inputs: float) -> dict[str, float]:
    """Flow of all formulas, as a dict from formula name to flow."""
    return dict(
        zip(
            FORMULAS,
            _pipeline("rm_comp_pipeline_flow_all", None, inputs, ((), 8), single=single),
            strict=False,
        )
    )


def _solver(name: str) -> Callable[..., float]:
    def function(formula: str, q: float, *, single: bool = False, **inputs: float) -> float:
        return _pipeline(f"rm_comp_pipeline_{name}", formula, inputs, ((q,), 1), single=single)[0]

    return function


_Solver = Callable[..., float]
pipeline_inlet_pressure: _Solver = _solver("inlet_pressure")
pipeline_outlet_pressure: _Solver = _solver("outlet_pressure")
pipeline_length: _Solver = _solver("length")
pipeline_diameter: _Solver = _solver("diameter")

from ._number_forms import _install as _install_number_forms

_install_number_forms(globals(), 'nozzle_pipeline')
