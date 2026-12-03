# Copyright (c) 2026 Kevin J. Rice
"""Package tests of part 1: the ctypes package over the C library."""

import ast
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path
from typing import NamedTuple

import pytest
import ricemath_fluid_compressible as package

from .test_replay import expected_status

ROOT = Path(__file__).resolve().parents[2]
RESULTS = os.environ.get("RICEMATH_FLUID_COMPRESSIBLE_RESULTS")
VALID_INPUTS_PER_FUNCTION = 2
PART1 = [
    "isentropic_temperature_ratio",
    "isentropic_pressure_ratio",
    "isentropic_density_ratio",
    "isentropic_area_ratio",
    "fanno_temperature_ratio",
    "fanno_pressure_ratio",
    "fanno_density_ratio",
    "fanno_velocity_ratio",
    "fanno_total_pressure_ratio",
    "fanno_friction_parameter",
    "fanno_mach_from_friction_parameter",
    "fanno_mach_from_total_pressure_ratio",
    "fanno_mach_from_temperature_ratio",
    "fanno_mach_from_pressure_ratio",
    "isentropic_mach_from_temperature_ratio",
    "isentropic_mach_from_pressure_ratio",
    "isentropic_mach_from_density_ratio",
    "isentropic_mach_from_area_ratio",
    "normal_shock_mach",
    "normal_shock_pressure_ratio",
    "normal_shock_density_ratio",
    "normal_shock_temperature_ratio",
    "normal_shock_total_pressure_ratio",
    "normal_shock_pitot_ratio",
]


class Row(NamedTuple):
    """One line `R` of the table that the Rust core made (`fixture_results` example)."""

    kind: str
    function: str
    code: int
    args: list[float]
    status: int
    result: str
    invalid: str


def expect(*, ok: bool, message: str) -> None:
    """Fail the test with `message` unless `ok`."""
    if not ok:
        pytest.fail(message)


def _rows() -> list[Row]:
    # The bits come from the run of the Rust core in the gate step; no value is typed here.
    if not RESULTS:
        return []
    rows = []
    for line in Path(RESULTS).read_text(encoding="utf-8").splitlines():
        field = line.split("\t")
        if field[0] != "R" or field[2] not in PART1:
            continue
        args = [struct.unpack(">d", bytes.fromhex(h))[0] for h in field[4].split(",")]
        rows.append(Row(field[1], field[2], int(field[3]), args, int(field[5]), *field[6:8]))
    return rows


def _call(row: Row) -> float:
    name = row.function + ("_f32" if row.kind == "f32" else "")
    args = [*row.args, row.code] if row.code >= 0 else row.args
    return float(getattr(package, name)(*args))


def _bits(value: float) -> str:
    return struct.pack(">d", value).hex()


def _value_cases() -> list[pytest.ParameterSet]:
    seen: dict[tuple[str, str], int] = {}
    cases = []
    for row in _rows():
        key = (row.kind, row.function)
        if row.status == 0 and seen.get(key, 0) < VALID_INPUTS_PER_FUNCTION:
            seen[key] = seen.get(key, 0) + 1
            cases.append(pytest.param(row, id=f"{row.kind}-{row.function}-{seen[key]}"))
    return cases


def _module(function: str) -> str:
    for prefix in ("fanno_mach_from", "isentropic_mach_from"):
        if function.startswith(prefix):
            return f"{prefix}_inverse"
    return function.split("_", maxsplit=1)[0] + ("_shock" if function.startswith("normal") else "")


def _error_cases() -> list[pytest.ParameterSet]:
    first: dict[str, Row] = {}
    for row in _rows():
        if row.kind == "f64" and row.status != 0 and row.invalid != "-":
            first.setdefault(_module(row.function), row)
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
    expect(ok=isinstance(error, ValueError), message="not a ValueError")
    status = expected_status(row.function, row.status, row.invalid)
    expect(ok=error.status == status, message=f"status {error.status}")
    expect(ok=error.name == row.invalid, message=f"name {error.name}")
    expect(ok=error.position == (status >> 8) - 1, message=f"position {error.position}")
    expect(ok=bool(error.reason), message="empty reason")
    expect(ok=error.kind_name == "invalid_input", message=f"kind name {error.kind_name}")


def test_all_is_in_the_stub_with_the_same_parameter_names() -> None:
    """Every name of `__all__` is in `__init__.pyi`, with the parameter names of the function."""
    stub = ast.parse((Path(package.__file__).parent / "__init__.pyi").read_text(encoding="utf-8"))
    declared = {
        node.name: [arg.arg for arg in node.args.args]
        for node in stub.body
        if isinstance(node, ast.FunctionDef)
    }
    declared.update({node.name: [] for node in stub.body if isinstance(node, ast.ClassDef)})
    for name in package.__all__:
        expect(ok=name in declared, message=f"{name} is not in the stub")
        item = getattr(package, name)
        if inspect.isfunction(item):
            names = list(inspect.signature(item).parameters)
            expect(ok=names == declared[name], message=f"{name}: {names} != {declared[name]}")
    expect(ok=set(PART1) <= set(package.__all__), message="a function of part 1 is missing")


def test_version_is_the_cargo_version() -> None:
    """`__version__` equals the version of `Cargo.toml`."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    expect(ok=match is not None, message="no version in Cargo.toml")
    expect(ok=match is not None and package.__version__ == match.group(1), message="version")


def test_missing_library_fails_the_import() -> None:
    """A missing library file makes the import fail with `LibraryNotFoundError`."""
    env = {**os.environ, "RICEMATH_FLUID_COMPRESSIBLE_LIB": str(ROOT / "target" / "none.so")}
    env["PYTHONPATH"] = str(ROOT / "python")
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_fluid_compressible"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    expect(ok=run.returncode != 0, message="the import worked")
    expect(ok="LibraryNotFoundError" in run.stderr, message=run.stderr)
