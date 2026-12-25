# Copyright (c) 2026 Kevin J. Rice
"""Loader and ctypes mirrors of the C library `ricemath_fluid_compressible_capi`."""

import ctypes
import functools
import importlib.machinery
import importlib.util
import os
import sys
from pathlib import Path

LIB_ENV = "RICEMATH_FLUID_COMPRESSIBLE_LIB"
ROOT = Path(__file__).resolve().parents[2]

DETAIL_EXPECTED = 1
DETAIL_FOUND = 2
DETAIL_INDEX = 4
DETAIL_EXPECTED_VALUE = 8
DETAIL_FOUND_VALUE = 16

# C argument kinds: "f" is the float type of the call (double, or float for the `_f32` twin),
# "i" is int32_t. The output pointer and `detail` come last and are not listed.
# The order is the export order of `capi/src/lib.rs` (the order of the header).
PROTOTYPES: dict[str, str] = {
    "isentropic_temperature_ratio": "ff",
    "isentropic_pressure_ratio": "ff",
    "isentropic_density_ratio": "ff",
    "isentropic_area_ratio": "ff",
    "isentropic_mach_from_temperature_ratio": "ff",
    "isentropic_mach_from_pressure_ratio": "ff",
    "isentropic_mach_from_density_ratio": "ff",
    "isentropic_mach_from_area_ratio": "ffi",
    "normal_shock_mach": "ff",
    "normal_shock_pressure_ratio": "ff",
    "normal_shock_density_ratio": "ff",
    "normal_shock_temperature_ratio": "ff",
    "normal_shock_total_pressure_ratio": "ff",
    "normal_shock_pitot_ratio": "ff",
    "oblique_shock_deflection": "fff",
    "oblique_shock_downstream_mach": "fff",
    "oblique_shock_max_deflection": "ff",
    "oblique_shock_max_deflection_wave_angle": "ff",
    "oblique_shock_sonic_wave_angle": "ff",
    "oblique_shock_sonic_deflection": "ff",
    "prandtl_meyer_angle": "ff",
    "prandtl_meyer_max_angle": "f",
    "prandtl_meyer_mach": "ff",
    "expansion_fan_mach": "fff",
    "mach_angle": "f",
    "fanno_temperature_ratio": "ff",
    "fanno_pressure_ratio": "ff",
    "fanno_density_ratio": "ff",
    "fanno_velocity_ratio": "ff",
    "fanno_total_pressure_ratio": "ff",
    "fanno_friction_parameter": "ff",
    "rayleigh_pressure_ratio": "ff",
    "rayleigh_temperature_ratio": "ff",
    "rayleigh_density_ratio": "ff",
    "rayleigh_velocity_ratio": "ff",
    "rayleigh_total_temperature_ratio": "ff",
    "rayleigh_total_pressure_ratio": "ff",
    "normal_shock_mach_from_pressure_ratio": "ff",
    "normal_shock_mach_from_density_ratio": "ff",
    "normal_shock_mach_from_temperature_ratio": "ff",
    "normal_shock_mach_from_total_pressure_ratio": "ff",
    "normal_shock_mach_from_downstream_mach": "ff",
    "fanno_mach_from_temperature_ratio": "ff",
    "fanno_mach_from_pressure_ratio": "ff",
    "rayleigh_mach_from_pressure_ratio": "ff",
    "fanno_mach_from_friction_parameter": "ffi",
    "fanno_mach_from_total_pressure_ratio": "ffi",
    "rayleigh_mach_from_total_temperature_ratio": "ffi",
    "rayleigh_mach_from_total_pressure_ratio": "ffi",
    "oblique_shock_wave_angle": "fffi",
}

# The functions without a detail argument: name -> (result type, argument types).
FIXED = {
    "error_kind": (ctypes.c_int32, (ctypes.c_int32,)),
    "error_kind_name": (ctypes.c_char_p, (ctypes.c_int32,)),
    "status_name": (ctypes.c_char_p, (ctypes.c_int32,)),
    "version": (ctypes.c_char_p, ()),
}


class LibraryNotFoundError(OSError):
    """The C library is in none of the places that `load` looks."""


class Detail(ctypes.Structure):
    """Mirror of `rm_comp_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


class MeasuredOut(ctypes.Structure):
    """Mirror of `rm_measured_out`."""

    _fields_ = (("value", ctypes.c_double), ("std_dev", ctypes.c_double), ("note", ctypes.c_int32))


class MeasuredOutF32(ctypes.Structure):
    """Mirror of `rm_measured_out_f32`."""

    _fields_ = (("value", ctypes.c_float), ("std_dev", ctypes.c_float), ("note", ctypes.c_int32))


def library_name() -> str:
    """File name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_fluid_compressible_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_fluid_compressible_capi.dylib"
    return "libricemath_fluid_compressible_capi.so"


def _bundled_path() -> Path:
    """Return the copy inside an installed wheel: `_lib/` next to this file."""
    return Path(__file__).resolve().parent / "_lib" / library_name()


def _default_path() -> Path:
    """Return the release build of the checkout."""
    return ROOT / "target" / "release" / library_name()


def _module_path() -> Path | None:
    """Return the file of the pyo3 module, found without an import (it holds the C exports)."""
    name = f"{__package__}._native_pyo3"
    try:
        spec = importlib.util.find_spec(name)
    except (ImportError, ValueError):
        # A test or a caller may have put None in sys.modules for the name: look at the folder.
        spec = None
    if spec is None:
        spec = importlib.machinery.PathFinder.find_spec(name, [str(Path(__file__).parent)])
    if spec is None or not spec.origin:
        return None
    return Path(spec.origin)


def _bind(lib: ctypes.CDLL) -> None:
    kinds = {"i": ctypes.c_int32}
    for name, letters in PROTOTYPES.items():
        for float_type, suffix in ((ctypes.c_double, ""), (ctypes.c_float, "_f32")):
            native = getattr(lib, f"rm_comp_{name}{suffix}")
            kinds["f"] = float_type
            native.argtypes = [
                *(kinds[letter] for letter in letters),
                ctypes.POINTER(float_type),
                ctypes.POINTER(Detail),
            ]
            native.restype = ctypes.c_int32
            propagate = getattr(lib, f"rm_comp_{name}{suffix}_propagate")
            pointer = ctypes.POINTER(float_type)
            out_type = MeasuredOutF32 if suffix else MeasuredOut
            propagate.argtypes = [
                pointer,
                pointer,
                pointer,
                *([ctypes.c_int32] if letters.endswith("i") else []),
                ctypes.POINTER(out_type),
                pointer,
                ctypes.POINTER(Detail),
            ]
            propagate.restype = ctypes.c_int32
    lib.rm_fluid_compressible_note_text.argtypes = [ctypes.c_int32]
    lib.rm_fluid_compressible_note_text.restype = ctypes.c_char_p
    lib.rm_fluid_compressible_u_status_name.argtypes = [ctypes.c_int32]
    lib.rm_fluid_compressible_u_status_name.restype = ctypes.c_char_p
    for name, (result, arguments) in FIXED.items():
        native = getattr(lib, f"rm_comp_{name}")
        native.argtypes = list(arguments)
        native.restype = result


@functools.cache
def load() -> ctypes.CDLL:
    """Load the C library once.

    The places, in order: the path in the environment, `_lib/` next to this file (an
    installed wheel), the release build of the checkout, the file of the pyo3 module.
    """
    given = os.environ.get(LIB_ENV)
    bundled = _bundled_path()
    default = _default_path()
    if given:
        path = Path(given)
    elif bundled.is_file():
        path = bundled
    elif default.is_file():
        path = default
    else:
        path = _module_path() or default
    if not path.is_file():
        message = (
            f"library not found: {LIB_ENV}={given!r}, bundled {bundled}, default {default}"
            f" and module file {_module_path()}"
        )
        raise LibraryNotFoundError(message)
    lib = ctypes.CDLL(str(path))
    _bind(lib)
    return lib
