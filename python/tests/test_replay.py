# Copyright (c) 2026 Kevin J. Rice
"""Replay of every fixture row through the package, with the bits of the Rust core.

The lines come from `wasm/examples/fixture_results.rs`: `R`, type, function, branch code, the
bits of the arguments, status, result bits and invalid input name (tab-separated), then
`END <count>`. The helpers below are imported by the thread test of the next part.
"""

import inspect
import os
import struct
from pathlib import Path
from typing import NamedTuple

import pytest
import ricemath_fluid_compressible as package
from ricemath_fluid_compressible import FluidCompressibleError

VARIABLE = "RICEMATH_FLUID_COMPRESSIBLE_RESULTS"
MAX_REPORTED = 10

# Function name of the file -> positions in the full call where the branch code goes
# (an empty tuple: the function has only float arguments). The package function is the
# same name, with `_f32` added for the f32 lines.
TABLE: dict[str, tuple[int, ...]] = {
    "isentropic_temperature_ratio": (),
    "isentropic_pressure_ratio": (),
    "isentropic_density_ratio": (),
    "isentropic_area_ratio": (),
    "fanno_temperature_ratio": (),
    "fanno_pressure_ratio": (),
    "fanno_density_ratio": (),
    "fanno_velocity_ratio": (),
    "fanno_total_pressure_ratio": (),
    "fanno_friction_parameter": (),
    "fanno_mach_from_friction_parameter": (2,),
    "fanno_mach_from_total_pressure_ratio": (2,),
    "fanno_mach_from_temperature_ratio": (),
    "fanno_mach_from_pressure_ratio": (),
    "isentropic_mach_from_temperature_ratio": (),
    "isentropic_mach_from_pressure_ratio": (),
    "isentropic_mach_from_density_ratio": (),
    "isentropic_mach_from_area_ratio": (2,),
    "normal_shock_mach": (),
    "normal_shock_pressure_ratio": (),
    "normal_shock_density_ratio": (),
    "normal_shock_temperature_ratio": (),
    "normal_shock_total_pressure_ratio": (),
    "normal_shock_pitot_ratio": (),
    "normal_shock_mach_from_pressure_ratio": (),
    "normal_shock_mach_from_density_ratio": (),
    "normal_shock_mach_from_temperature_ratio": (),
    "normal_shock_mach_from_downstream_mach": (),
    "normal_shock_mach_from_total_pressure_ratio": (),
    "oblique_shock_deflection": (),
    "oblique_shock_downstream_mach": (),
    "oblique_shock_max_deflection": (),
    "oblique_shock_max_deflection_wave_angle": (),
    "oblique_shock_sonic_wave_angle": (),
    "oblique_shock_sonic_deflection": (),
    "oblique_shock_wave_angle": (3,),
    "prandtl_meyer_angle": (),
    "prandtl_meyer_max_angle": (),
    "prandtl_meyer_mach": (),
    "expansion_fan_mach": (),
    "mach_angle": (),
    "rayleigh_pressure_ratio": (),
    "rayleigh_temperature_ratio": (),
    "rayleigh_density_ratio": (),
    "rayleigh_velocity_ratio": (),
    "rayleigh_total_temperature_ratio": (),
    "rayleigh_total_pressure_ratio": (),
    "rayleigh_mach_from_total_temperature_ratio": (2,),
    "rayleigh_mach_from_total_pressure_ratio": (2,),
    "rayleigh_mach_from_pressure_ratio": (),
}


class Line(NamedTuple):
    """One `R` line of the table that the Rust core made."""

    kind: str
    function: str
    code: int
    args: list[float]
    status: int
    result: str
    invalid: str


def bits(value: float) -> str:
    """Return the 16 hex digits of the f64 bit pattern of `value`."""
    return struct.pack(">d", value).hex()


def results_path() -> Path:
    """Return the file of the Rust results; fail (not skip) when the variable is unset."""
    value = os.environ.get(VARIABLE)
    if not value:
        pytest.fail(f"the environment variable {VARIABLE} is not set")
    return Path(value)


def decode(line: str) -> Line:
    """Decode one `R` line."""
    field = line.split("\t")
    args = [struct.unpack(">d", bytes.fromhex(h))[0] for h in field[4].split(",") if h]
    return Line(field[1], field[2], int(field[3]), args, int(field[5]), field[6], field[7])


def read_lines(path: Path) -> tuple[list[Line], int]:
    """All `R` lines of the file and the count of its `END` line (-1 when missing)."""
    lines: list[Line] = []
    end = -1
    for text in path.read_text(encoding="utf-8").splitlines():
        if text.startswith("R\t"):
            lines.append(decode(text))
        elif text.startswith("END "):
            end = int(text[4:])
    return lines, end


def call_arguments(line: Line) -> list[float]:
    """Return the package arguments: the floats, with the branch code at its places."""
    full = list(line.args)
    for position in TABLE[line.function]:
        full.insert(position, line.code)
    return full


def expected_status(function: str, kind: int, invalid: str) -> int:
    """Encode the C argument position; the native Rust table contains only the kind."""
    if kind != 1:
        return kind
    parameters = list(inspect.signature(getattr(package, function)).parameters)
    return kind + 256 * (parameters.index(invalid) + 1)


def compare(line: Line) -> str | None:
    """Call the package for `line`; return the difference as text, or None when equal."""
    name = line.function + ("_f32" if line.kind == "f32" else "")
    at = f"{line.kind} {line.function}{tuple(line.args)} code {line.code}"
    status = expected_status(name, line.status, line.invalid)
    want = f"0 {line.result}" if status == 0 else f"{status} {line.invalid}"
    try:
        got = f"0 {bits(float(getattr(package, name)(*call_arguments(line))))}"
    except FluidCompressibleError as error:
        got = f"{error.status} {error.name or '-'}"
    return None if got == want else f"{at}: rust {want}, package {got}"


def test_fixture_rows_replay() -> None:
    """Every `R` line gives the same status, result bits and detail field in the package."""
    lines, _ = read_lines(results_path())
    differences = [d for line in lines if (d := compare(line)) is not None]
    if differences:
        shown = "\n".join(differences[:MAX_REPORTED])
        pytest.fail(f"{len(differences)} of {len(lines)} lines differ; first:\n{shown}")


def test_every_function_covered() -> None:
    """Every function of the file has a table entry and the `R` count equals `END`."""
    lines, end = read_lines(results_path())
    names = {line.function for line in lines}
    missing = sorted(names - TABLE.keys())
    assert not missing, f"no table entry for {missing}"
    unused = sorted(TABLE.keys() - names)
    assert not unused, f"no line for {unused}"
    assert len(lines) == end, f"{len(lines)} R lines, END {end}"
    assert {line.kind for line in lines} == {"f64", "f32"}
