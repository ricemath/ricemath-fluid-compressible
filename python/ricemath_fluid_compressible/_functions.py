# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table by one factory."""

import ctypes
import enum
import inspect
from collections.abc import Callable

from ._errors import check
from ._native import PROTOTYPES, Detail, load

PACKAGE = "ricemath_fluid_compressible"


class Regime(enum.IntEnum):
    """Flow regime of an inverse that has two roots."""

    SUBSONIC = 0
    SUPERSONIC = 1


# Name and parameter names in the C order (the output and `detail` are not parameters).
TABLE: tuple[tuple[str, tuple[str, ...]], ...] = (
    ("isentropic_temperature_ratio", ("gamma", "mach")),
    ("isentropic_pressure_ratio", ("gamma", "mach")),
    ("isentropic_density_ratio", ("gamma", "mach")),
    ("isentropic_area_ratio", ("gamma", "mach")),
    ("fanno_temperature_ratio", ("gamma", "mach")),
    ("fanno_pressure_ratio", ("gamma", "mach")),
    ("fanno_density_ratio", ("gamma", "mach")),
    ("fanno_velocity_ratio", ("gamma", "mach")),
    ("fanno_total_pressure_ratio", ("gamma", "mach")),
    ("fanno_friction_parameter", ("gamma", "mach")),
    ("fanno_mach_from_friction_parameter", ("gamma", "value", "regime")),
    ("fanno_mach_from_total_pressure_ratio", ("gamma", "ratio", "regime")),
    ("fanno_mach_from_temperature_ratio", ("gamma", "ratio")),
    ("fanno_mach_from_pressure_ratio", ("gamma", "ratio")),
    ("isentropic_mach_from_temperature_ratio", ("gamma", "ratio")),
    ("isentropic_mach_from_pressure_ratio", ("gamma", "ratio")),
    ("isentropic_mach_from_density_ratio", ("gamma", "ratio")),
    ("isentropic_mach_from_area_ratio", ("gamma", "ratio", "regime")),
    ("normal_shock_mach", ("gamma", "mach")),
    ("normal_shock_pressure_ratio", ("gamma", "mach")),
    ("normal_shock_density_ratio", ("gamma", "mach")),
    ("normal_shock_temperature_ratio", ("gamma", "mach")),
    ("normal_shock_total_pressure_ratio", ("gamma", "mach")),
    ("normal_shock_pitot_ratio", ("gamma", "mach")),
    ("normal_shock_mach_from_pressure_ratio", ("gamma", "ratio")),
    ("normal_shock_mach_from_density_ratio", ("gamma", "ratio")),
    ("normal_shock_mach_from_temperature_ratio", ("gamma", "ratio")),
    ("normal_shock_mach_from_downstream_mach", ("gamma", "mach2")),
    ("normal_shock_mach_from_total_pressure_ratio", ("gamma", "ratio")),
    ("oblique_shock_deflection", ("gamma", "mach", "beta")),
    ("oblique_shock_downstream_mach", ("gamma", "mach", "beta")),
    ("oblique_shock_max_deflection", ("gamma", "mach")),
    ("oblique_shock_max_deflection_wave_angle", ("gamma", "mach")),
    ("oblique_shock_sonic_wave_angle", ("gamma", "mach")),
    ("oblique_shock_sonic_deflection", ("gamma", "mach")),
    ("oblique_shock_wave_angle", ("gamma", "mach", "theta", "branch")),
    ("prandtl_meyer_angle", ("gamma", "mach")),
    ("prandtl_meyer_max_angle", ("gamma",)),
    ("prandtl_meyer_mach", ("gamma", "nu")),
    ("expansion_fan_mach", ("gamma", "mach", "turn")),
    ("mach_angle", ("mach",)),
    ("rayleigh_pressure_ratio", ("gamma", "mach")),
    ("rayleigh_temperature_ratio", ("gamma", "mach")),
    ("rayleigh_density_ratio", ("gamma", "mach")),
    ("rayleigh_velocity_ratio", ("gamma", "mach")),
    ("rayleigh_total_temperature_ratio", ("gamma", "mach")),
    ("rayleigh_total_pressure_ratio", ("gamma", "mach")),
    ("rayleigh_mach_from_total_temperature_ratio", ("gamma", "ratio", "regime")),
    ("rayleigh_mach_from_total_pressure_ratio", ("gamma", "ratio", "regime")),
    ("rayleigh_mach_from_pressure_ratio", ("gamma", "ratio")),
)


def _make(name: str, params: tuple[str, ...], *, single: bool) -> Callable[..., float]:
    suffix = "_f32" if single else ""
    cname = f"rm_comp_{name}{suffix}"
    c_type = ctypes.c_float if single else ctypes.c_double
    if len(params) != len(PROTOTYPES[name]):
        message = f"{name}: the table and PROTOTYPES differ"
        raise ValueError(message)
    signature = inspect.Signature(
        [
            inspect.Parameter(
                param,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=Regime | int if param in {"regime", "branch"} else float,
            )
            for param in params
        ],
        return_annotation=float,
    )

    def function(*args: float, **kwargs: float) -> float:
        bound = signature.bind(*args, **kwargs)
        out = c_type()
        detail = Detail()  # one struct for each call: nothing is shared between threads
        native = getattr(load(), cname)
        code = native(*bound.args, ctypes.byref(out), ctypes.byref(detail))
        check(code, detail)
        return out.value

    function.__name__ = f"{name}{suffix}"
    function.__qualname__ = function.__name__
    function.__module__ = PACKAGE
    function.__signature__ = signature  # type: ignore[attr-defined]
    function.__doc__ = (
        f"Call `{cname}({', '.join(params)}, out, detail)` and return `out`.\n\n"
        "Raises a `FluidCompressibleError` subclass when the status is not zero."
    )
    return function


FUNCTIONS: dict[str, Callable[..., float]] = {
    f"{name}{suffix}": _make(name, params, single=bool(suffix))
    for name, params in TABLE
    for suffix in ("", "_f32")
}
