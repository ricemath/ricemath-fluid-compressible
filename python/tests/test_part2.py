# Copyright (c) 2026 Kevin J. Rice
"""Package tests of part 2: the other 26 functions over the C library."""

import os
import struct
from pathlib import Path

import pytest
import ricemath_fluid_compressible as package

from .test_part1 import Row, _bits, _call, expect
from .test_replay import expected_status

RESULTS = os.environ.get("RICEMATH_FLUID_COMPRESSIBLE_RESULTS")
VALID_INPUTS_PER_FUNCTION = 2
PART2 = [
    "normal_shock_mach_from_pressure_ratio",
    "normal_shock_mach_from_density_ratio",
    "normal_shock_mach_from_temperature_ratio",
    "normal_shock_mach_from_downstream_mach",
    "normal_shock_mach_from_total_pressure_ratio",
    "oblique_shock_deflection",
    "oblique_shock_downstream_mach",
    "oblique_shock_max_deflection",
    "oblique_shock_max_deflection_wave_angle",
    "oblique_shock_sonic_wave_angle",
    "oblique_shock_sonic_deflection",
    "oblique_shock_wave_angle",
    "prandtl_meyer_angle",
    "prandtl_meyer_max_angle",
    "prandtl_meyer_mach",
    "expansion_fan_mach",
    "mach_angle",
    "rayleigh_pressure_ratio",
    "rayleigh_temperature_ratio",
    "rayleigh_density_ratio",
    "rayleigh_velocity_ratio",
    "rayleigh_total_temperature_ratio",
    "rayleigh_total_pressure_ratio",
    "rayleigh_mach_from_total_temperature_ratio",
    "rayleigh_mach_from_total_pressure_ratio",
    "rayleigh_mach_from_pressure_ratio",
]


def _rows() -> list[Row]:
    # The bits come from one run of the Rust core in the gate step (hex of the f64 bit
    # pattern; the f32 values are widened first, as `struct.pack("<f", v)` would round
    # them back). No value is typed here.
    if not RESULTS:
        return []
    rows = []
    for line in Path(RESULTS).read_text(encoding="utf-8").splitlines():
        field = line.split("\t")
        if field[0] != "R" or field[2] not in PART2:
            continue
        args = [struct.unpack(">d", bytes.fromhex(h))[0] for h in field[4].split(",") if h]
        rows.append(Row(field[1], field[2], int(field[3]), args, int(field[5]), *field[6:8]))
    return rows


def _module(function: str) -> str:
    if function.startswith("normal_shock"):
        return "normal_shock_inverse"
    if function == "oblique_shock_wave_angle":
        return "oblique_wave"
    if function.startswith("oblique"):
        return "oblique"
    if function.startswith("rayleigh_mach_from"):
        return "rayleigh_inverse"
    if function.startswith("rayleigh"):
        return "rayleigh"
    return "prandtl_meyer"


def _value_cases() -> list[object]:
    groups: dict[tuple[str, str], list[Row]] = {}
    for row in _rows():
        if row.status == 0:
            groups.setdefault((row.kind, row.function), []).append(row)
    return [
        pytest.param(row, id=f"{kind}-{function}-{index}")
        for (kind, function), rows in groups.items()
        for index, row in enumerate(rows[:VALID_INPUTS_PER_FUNCTION], start=1)
    ]


def _error_cases() -> list[object]:
    bad = [r for r in _rows() if r.kind == "f64" and r.status != 0 and r.invalid != "-"]
    first = {_module(r.function): r for r in reversed(bad)}
    return [pytest.param(row, id=module) for module, row in first.items()]


@pytest.mark.parametrize("row", _value_cases())
def test_value_has_the_bits_of_the_rust_core(row: Row) -> None:
    """Each function and its `_f32` twin return the bits of the Rust core."""
    expect(ok=_bits(_call(row)) == row.result, message=f"bits differ for {row}")


@pytest.mark.parametrize("row", _error_cases())
def test_error_has_the_status_name_reason_and_position(row: Row) -> None:
    """An error input raises the class with the data of the C code and detail."""
    with pytest.raises(package.InvalidInputError) as caught:
        _call(row)
    error = caught.value
    status = expected_status(row.function, row.status, row.invalid)
    expect(ok=error.status == status, message=f"status {error.status}")
    expect(ok=error.name == row.invalid, message=f"name {error.name}")
    expect(ok=error.position == (status >> 8) - 1, message=f"position {error.position}")
    expect(ok=bool(error.reason), message="empty reason")


def test_every_function_of_the_row_is_exported_with_its_twin() -> None:
    """Each name of this row and its `_f32` twin is in `__all__` and callable."""
    exported = vars(package)["__all__"]
    for name in PART2:
        expect(ok=name in exported, message=f"{name} missing")
        expect(ok=f"{name}_f32" in exported, message=f"{name}_f32 missing")
        expect(ok=callable(getattr(package, name)), message=f"{name} not callable")
