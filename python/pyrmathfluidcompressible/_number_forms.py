# Copyright (c) 2027 Kevin J. Rice
"""One type dispatcher for the generated scalar number-form specifications."""

import ctypes
import functools
import inspect
import math
import sys
from fractions import Fraction
from typing import Any, Protocol

from . import _errors
from ._native import Detail, load
from ._number_specs import PIPELINES, SPECS


class _Float32(Protocol):
    """A single precision scalar; numpy is optional and is never imported here."""

    @property
    def itemsize(self) -> int: ...
    def __float__(self) -> float: ...


_Real = float | int | Fraction | _Float32


class _Ratio(ctypes.Structure):
    """The C exact input and output pair."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _is_float32(value: object) -> bool:
    numpy = sys.modules.get("numpy")
    return numpy is not None and type(value) is getattr(numpy, "float32", None)


def _checked_float(value: Any) -> float:
    result = float(value)
    if isinstance(value, int) and (not math.isfinite(result) or int(result) != value):
        raise ValueError("integer cannot be held exactly by float")
    return result


def _pair(value: int | Fraction) -> _Ratio:
    ratio = Fraction(value)
    if not (-(2**63) <= ratio.numerator < 2**63 and 0 < ratio.denominator < 2**63):
        raise OverflowError("ratio numerator and denominator must fit signed 64 bits")
    return _Ratio(ratio.numerator, ratio.denominator)


def _decode(name: str, out: Any, namespace: dict[str, Any]) -> Any:
    constructors = {
        "conical_shock_flow_taylor_maccoll": (3, "ConeFlow"),
        "oblique_shock_regular_reflection": (6, "RegularReflection"),
        "vibrational_normal_shock": (3, "VibrationalShock"),
        "isothermal_mass_flux": (3, "IsothermalFlow"),
        "adiabatic_mass_flux": (6, "AdiabaticFlow"),
    }
    if name in constructors:
        count, constructor = constructors[name]
        values = list(out[:count])
        if name in {"isothermal_mass_flux", "adiabatic_mass_flux"}:
            values[-1] = bool(values[-1])
        return namespace[constructor](*values)
    if name == "nozzle_regime":
        return namespace["REGIMES"][out[0]]
    if name == "nozzle_discharge_mass_flow":
        return out[0], bool(out[1])
    count = {
        "shock_polar_velocity": 2,
        "shock_polar_pressure": 2,
        "nozzle_pressure_ratios": 3,
        "nozzle_shock_location": 4,
    }.get(name, 1)
    return out[0] if count == 1 else tuple(out[:count])


def _ratio_call(
    name: str, args: tuple[Any, ...], spec: Any, namespace: dict[str, Any]
) -> Any:
    _, params, _, ratio, _ = spec
    exact = ratio == "exact"
    whole = all(
        type(arg) is int for arg, (_, real) in zip(args, params, strict=True) if real
    )
    suffix = "_i64" if whole else "_ratio"
    native = getattr(load(), f"rm_comp_{name}{suffix}")
    kind = ctypes.c_int64 if whole else _Ratio
    output = (
        _Ratio
        if exact
        else ctypes.c_int32
        if name == "nozzle_regime"
        else ctypes.c_double
    )
    native.argtypes = [kind if real else ctypes.c_int32 for _, real in params] + [
        ctypes.POINTER(output),
        ctypes.POINTER(Detail),
    ]
    native.restype = ctypes.c_int32
    converted = []
    for arg, (_, real) in zip(args, params, strict=True):
        if not real:
            converted.append(int(arg))
        elif whole:
            _pair(arg)
            if not exact:
                _checked_float(arg)
            converted.append(arg)
        else:
            if not exact and Fraction(arg).denominator == 1:
                _checked_float(Fraction(arg).numerator)
            converted.append(_pair(arg))
    out = (output * 6)()
    detail = Detail()
    _call_public(
        _errors.check, (native(*converted, out, ctypes.byref(detail)), detail), {}
    )
    if exact:
        return Fraction(out[0].num, out[0].den)
    return _decode(name, out, namespace)


def _call_public(function: Any, args: Any, kwargs: Any) -> Any:
    """Preserve the active package backend's error classes for calls through ctypes."""
    try:
        return function(*args, **kwargs)
    except _errors.FluidCompressibleError as error:
        package = sys.modules["pyrmathfluidcompressible"]
        public_class = getattr(package, type(error).__name__)
        if public_class is type(error):
            raise
        public_error = public_class(str(error))
        public_error.__dict__.update(error.__dict__)
        raise public_error from None


def _convert_exact_inputs(bound: inspect.BoundArguments, params: Any) -> None:
    """Check integers before passing mixed inputs to the plain backend."""
    values = bound.args
    keys = list(bound.signature.parameters)
    for index, (_, real) in enumerate(params):
        if real and isinstance(values[index], (int, Fraction)):
            bound.arguments[keys[index]] = _checked_float(values[index])


def _binding_signature(original: inspect.Signature, params: Any) -> inspect.Signature:
    """Expand variadic native signatures using the registered C argument names."""
    if any(
        p.kind == inspect.Parameter.VAR_POSITIONAL for p in original.parameters.values()
    ):
        return inspect.Signature(
            [
                inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD)
                for p, _ in params
            ]
        )
    return original


def _make(
    name: str, plain: Any, single: Any, spec: Any, namespace: dict[str, Any]
) -> Any:
    _, params, f32, ratio, integer = spec
    original = inspect.signature(plain)
    signature = _binding_signature(original, params)

    @functools.wraps(plain)
    def function(*args: Any, **kwargs: Any) -> Any:
        bound = signature.bind(*args, **kwargs)
        values = bound.args[: len(params)]
        reals = [a for a, (_, real) in zip(values, params, strict=True) if real]
        if any(isinstance(a, bool) for a in values):
            raise TypeError("bool is not a real argument or a branch code")
        if (
            reals
            and all(_is_float32(a) for a in reals)
            and "single" not in bound.arguments
        ):
            if f32 == "-":
                raise TypeError("this function has no f32 form")
            return _call_public(single, bound.args, bound.kwargs)
        exact_inputs = any(isinstance(a, (int, Fraction)) for a in reals)
        if exact_inputs and not any(isinstance(a, float) for a in reals):
            if ratio == "-" or (integer == "-" and all(type(a) is int for a in reals)):
                raise TypeError("this function has no ratio or integer form")
            if all(isinstance(a, (int, Fraction)) for a in reals):
                return _ratio_call(name, values, spec, namespace)
        if exact_inputs:
            _convert_exact_inputs(bound, params)
        return _call_public(plain, bound.args, bound.kwargs)

    described = {
        "__signature__": original.replace(
            parameters=[
                p.replace(annotation=_Real)
                if index < len(params) and params[index][1]
                else p
                for index, p in enumerate(original.parameters.values())
            ],
            return_annotation=float | Fraction
            if ratio == "exact"
            else original.return_annotation,
        )
    }
    for attribute, value in described.items():
        setattr(function, attribute, value)
    function.__annotations__ = {p: _Real if real else int for p, real in params}
    function.__annotations__["return"] = (
        float | Fraction if ratio == "exact" else original.return_annotation
    )
    return function


def _install(namespace: dict[str, Any], module: str) -> None:
    """Wrap existing public names; explicit f32 names and exports stay unchanged."""
    if module == "nozzle_pipeline":
        for name in PIPELINES:
            namespace[name] = _pipeline_form(namespace[name])
    for name, spec in SPECS.items():
        if spec[0] == module and name in namespace:
            namespace[name] = _make(
                name, namespace[name], namespace[name + "_f32"], spec, namespace
            )


def _pipeline_form(plain: Any) -> Any:
    signature = inspect.signature(plain)

    @functools.wraps(plain)
    def function(*args: Any, **kwargs: Any) -> Any:
        bound = signature.bind(*args, **kwargs)
        inputs = bound.arguments.get("inputs", {})
        values = list(inputs.values())
        if "q" in bound.arguments:
            values.append(bound.arguments["q"])
        if any(isinstance(value, bool) for value in values):
            raise TypeError("bool is not a real argument")
        if values and all(_is_float32(value) for value in values):
            bound.arguments.setdefault("single", True)
        elif any(isinstance(value, Fraction) for value in values) or (
            values and all(isinstance(value, int) for value in values)
        ):
            raise TypeError("pipeline structures have no ratio form")
        else:
            for key, value in inputs.items():
                if isinstance(value, int):
                    inputs[key] = _checked_float(value)
            if "q" in bound.arguments and isinstance(bound.arguments["q"], int):
                bound.arguments["q"] = _checked_float(bound.arguments["q"])
        return _call_public(plain, bound.args, bound.kwargs)

    return function
