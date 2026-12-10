# Copyright (c) 2026 Kevin J. Rice
"""Replay of every fixture row through the package, with the bits of the Rust core.

The lines come from `wasm/examples/fixture_results.rs`: `R`, type, function, branch code, the
bits of the arguments, status, result bits and invalid input name (tab-separated), then
`END <count>`. The helpers below are imported by the thread test of the next part.
"""

import asyncio
import importlib
import inspect
import os
import struct
import sys
from pathlib import Path
from types import ModuleType, SimpleNamespace
from typing import NamedTuple

import pyrmathfluidcompressible as package
import pytest
from pyrmathfluidcompressible import FluidCompressibleError, _errors
from pyrmathfluidcompressible._functions import FUNCTIONS

VARIABLE = "RICEMATH_FLUID_COMPRESSIBLE_RESULTS"
# Set to 1 by the wheel step of tools/gate.sh: the pyo3 module must be present.
REQUIRE_PYO3 = "PYRMATHFLUIDCOMPRESSIBLE_REQUIRE_PYO3"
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


def run_process(args: list[str], cwd: Path, timeout: float) -> tuple[int, str, str]:
    """Run a fixed command with asyncio and return its status, stdout and stderr."""

    async def go() -> tuple[int, str, str]:
        child = await asyncio.create_subprocess_exec(
            *args,
            cwd=cwd,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
        out, err = await asyncio.wait_for(child.communicate(), timeout)
        return child.returncode or 0, out.decode(), err.decode()

    return asyncio.run(go())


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


def expected_status(function: str, kind: int, invalid: str, layer: object = package) -> int:
    """Encode the C argument position; the native Rust table contains only the kind."""
    if kind != 1:
        return kind
    parameters = list(inspect.signature(getattr(layer, function)).parameters)
    return kind + 256 * (parameters.index(invalid) + 1)


def compare(line: Line, layer: object = package) -> str | None:
    """Call `layer` (default: the package) for `line`; return the difference, or None."""
    name = line.function + ("_f32" if line.kind == "f32" else "")
    at = f"{line.kind} {line.function}{tuple(line.args)} code {line.code}"
    status = expected_status(name, line.status, line.invalid, layer)
    want = f"0 {line.result}" if status == 0 else f"{status} {line.invalid}"
    base = getattr(layer, "FluidCompressibleError", FluidCompressibleError)
    try:
        got = f"0 {bits(float(getattr(layer, name)(*call_arguments(line))))}"
    except base as error:
        got = f"{error.status} {error.name or '-'}"
    return None if got == want else f"{at}: rust {want}, package {got}"


def replay(layer: object = package) -> None:
    """Fail with the first differences when a line of the file differs in `layer`."""
    lines, _ = read_lines(results_path())
    differences = [d for line in lines if (d := compare(line, layer)) is not None]
    if differences:
        shown = "\n".join(differences[:MAX_REPORTED])
        pytest.fail(f"{len(differences)} of {len(lines)} lines differ; first:\n{shown}")


def pyo3_module() -> ModuleType:
    """Return the pyo3 module; fail when the gate requires it, else skip when it is not built."""
    try:
        return importlib.import_module("pyrmathfluidcompressible._native_pyo3")
    except ImportError as error:
        if os.environ.get(REQUIRE_PYO3) == "1":
            pytest.fail(f"pyrmathfluidcompressible._native_pyo3 does not import: {error}")
        pytest.skip("pyrmathfluidcompressible._native_pyo3 is not built here")


def ctypes_layer() -> SimpleNamespace:
    """Return the ctypes functions and the ctypes error base, as one namespace."""
    return SimpleNamespace(**FUNCTIONS, FluidCompressibleError=_errors.FluidCompressibleError)


def test_fixture_rows_replay() -> None:
    """Every `R` line gives the same status, result bits and detail field in the package."""
    replay()


def test_replay_through_pyo3_is_bit_equal() -> None:
    """Given the pyo3 module, when every f64 and f32 line runs through it, then bits match."""
    replay(pyo3_module())


def test_replay_through_ctypes_is_bit_equal() -> None:
    """Given the ctypes layer, when every f64 and f32 line runs through it, then bits match."""
    replay(ctypes_layer())


FALLBACK = """
import sys
sys.modules["pyrmathfluidcompressible._native_pyo3"] = None  # import of it raises ImportError
import pyrmathfluidcompressible as p
from pyrmathfluidcompressible import _errors
assert p._backend == "ctypes", p._backend
assert p.FluidCompressibleError is _errors.FluidCompressibleError
import test_replay
test_replay.replay()
print("FALLBACK OK", len(test_replay.read_lines(test_replay.results_path())[0]))
"""


def test_fallback_to_the_ctypes_layer() -> None:
    """Given no importable pyo3 module, when the package imports, then ctypes replays it."""
    results_path()
    here = Path(__file__).resolve().parent
    status, out, err = run_process([sys.executable, "-c", FALLBACK], here, 50)
    assert status == 0, out + err
    assert "FALLBACK OK" in out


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
