# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table by one factory."""

import ctypes
import enum
import inspect
import math
import warnings
from collections.abc import Callable
from typing import Any

from ._errors import NearLimitWarning, check
from ._native import PROTOTYPES, Detail, MeasuredOut, MeasuredOutF32, load

PACKAGE = "pyrmathfluidcompressible"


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


_PLAIN = (float, int)
_CODES = {"regime", "branch"}
_NOTE_NEAR_LIMIT = 1
_STATUS_UNAVAILABLE = 9


def _is_uncertain(value: object) -> bool:
    """Look for `nominal` and `std_dev`; called only after the plain numeric check failed."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _has_items(value: object) -> bool:
    """Check for an uncertain element in a list, tuple or array after the plain check failed."""
    try:
        return any(_is_uncertain(item) for item in value)  # type: ignore[attr-defined]
    except TypeError:
        return False


def _reject_batch(name: str, value: object) -> None:
    """Raise TypeError when `value` is a sequence or array that holds an uncertain element."""
    try:
        items = list(value)  # type: ignore[call-overload]
    except TypeError:
        return
    if any(_is_uncertain(item) for item in items):
        message = f"{name}: an uncertain element in a batch is not supported; pass scalars"
        raise TypeError(message)


def _correlation(items: list[object], stds: list[float]) -> list[float] | None:
    """Return the row-major correlation matrix from the covariance accessors, or None."""
    count = len(items)
    matrix = [1.0 if i == j else 0.0 for i in range(count) for j in range(count)]
    found = False
    for i in range(count):
        for j in range(count):
            if i == j or not (stds[i] > 0.0 and stds[j] > 0.0):
                continue
            accessor: Any = getattr(items[i], "covariance", None)
            if not callable(accessor) or not _is_uncertain(items[j]):
                continue
            cov = float(accessor(items[j]))  # type: ignore[arg-type]  # pyright: ignore[reportArgumentType]
            r = cov / (stds[i] * stds[j])
            matrix[i * count + j] = r
            found = found or r != 0.0
    return matrix if found else None


def _propagate(
    name: str, params: tuple[str, ...], bound_args: tuple[object, ...], *, single: bool
) -> object:
    """Evaluate with at least one uncertain argument through the C `_propagate` function."""
    reals = [(p, a) for p, a in zip(params, bound_args, strict=True) if p not in _CODES]
    for param, arg in reals:
        if type(arg) not in _PLAIN and not _is_uncertain(arg):
            _reject_batch(param, arg)
    values: list[float] = []
    stds: list[float] = []
    for _, arg in reals:
        if type(arg) in _PLAIN or not _is_uncertain(arg):
            values.append(float(arg))  # type: ignore[arg-type]
            stds.append(0.0)
        else:
            values.append(float(arg.nominal))  # type: ignore[attr-defined]
            stds.append(float(arg.std_dev))  # type: ignore[attr-defined]
    c_type = ctypes.c_float if single else ctypes.c_double
    count = len(reals)
    matrix = _correlation([a for _, a in reals], stds)
    suffix = "_f32" if single else ""
    native = getattr(load(), f"rm_comp_{name}{suffix}_propagate")
    out = (MeasuredOutF32 if single else MeasuredOut)()
    grad = (c_type * count)()
    detail = Detail()
    extra = [int(a) for p, a in zip(params, bound_args, strict=True) if p in _CODES]  # type: ignore[call-overload]  # pyright: ignore[reportArgumentType]
    code = native(
        (c_type * count)(*values),
        (c_type * count)(*stds),
        None if matrix is None else (c_type * (count * count))(*matrix),
        *extra,
        ctypes.byref(out),
        grad,
        ctypes.byref(detail),
    )
    check(code, detail)
    if out.note & 255 == _NOTE_NEAR_LIMIT:
        position = (out.note >> 8) - 1
        text = load().rm_fluid_compressible_note_text(out.note).decode()
        who = reals[position][0] if 0 <= position < count else "an input"
        warnings.warn(NearLimitWarning(f"{who}: {text}"), stacklevel=4)
    elif out.note or math.isnan(out.value):
        detail.field = b"output"
        detail.reason = b"the output has no correct standard deviation"
        check(_STATUS_UNAVAILABLE, detail)
    result: object = out.value
    for (_, arg), g in zip(reals, grad, strict=True):
        if type(arg) not in _PLAIN and _is_uncertain(arg):
            result = result + g * (arg - arg.nominal)  # type: ignore[attr-defined,operator]
    return result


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
        for arg in bound.args:
            if type(arg) is not float and type(arg) is not int:
                if any(
                    type(a) not in _PLAIN and (_is_uncertain(a) or _has_items(a))
                    for a in bound.args
                ):
                    return _propagate(name, params, bound.args, single=single)  # type: ignore[return-value]
                break
        out = c_type()
        detail = Detail()  # one struct for each call: nothing is shared between threads
        native = getattr(load(), cname)
        code = native(*bound.args, ctypes.byref(out), ctypes.byref(detail))
        check(code, detail)
        return out.value

    described = {
        "__name__": f"{name}{suffix}",
        "__qualname__": f"{name}{suffix}",
        "__module__": PACKAGE,
        "__signature__": signature,
        "__doc__": (
            f"Call `{cname}({', '.join(params)}, out, detail)` and return `out`.\n\n"
            "Raises a `FluidCompressibleError` subclass when the status is not zero."
        ),
    }
    for attribute, value in described.items():
        setattr(function, attribute, value)
    return function


FUNCTIONS: dict[str, Callable[..., float]] = {
    f"{name}{suffix}": _make(name, params, single=bool(suffix))
    for name, params in TABLE
    for suffix in ("", "_f32")
}
