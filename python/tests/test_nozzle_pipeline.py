# Copyright (c) 2026 Kevin J. Rice
"""Given the reference files of tests/, then the Python nozzle and pipeline functions agree."""

import re
from pathlib import Path
from typing import Any

import pytest
from pyrmathfluidcompressible import FluidCompressibleError
from pyrmathfluidcompressible import nozzle_pipeline as np_

ROOT = Path(__file__).resolve().parents[2]
TSV = (ROOT / "tests/data/nozzle_reference.tsv").read_text(encoding="utf-8")
REFS = (ROOT / "tests/pipeline/refs.rs").read_text(encoding="utf-8")


def rows(name: str) -> list[list[float]]:
    """Read reference rows with the given function name."""
    return [
        [float(x) for x in line.split("\t")[1:]]
        for line in TSV.splitlines()
        if line.startswith(name + "\t")
    ]


def close(got: float, want: float, tol: float) -> None:
    """Check the result against a relative tolerance."""
    assert abs(got - want) <= tol * abs(want), (got, want)


def test_nozzle_rows() -> None:
    """Given each reference row, when called, then the value is within the Rust tolerance."""
    for r in rows("critical"):
        close(np_.nozzle_critical_pressure_ratio(r[0]), r[1], 1e-11)
    for r in rows("param"):
        close(np_.nozzle_mass_flow_parameter(r[1], r[0]), r[2], 1e-11)
    for r in rows("cf"):
        close(
            np_.nozzle_thrust_coefficient(r[1], r[2], r[0]),
            r[3],
            1e-8 if r[1] < 1.01 else 1e-11,
        )
    for r in rows("shock"):
        out = np_.nozzle_shock_location(r[1], r[2], r[0])
        for got, want in zip(out, r[3:7], strict=False):
            close(got, want, 1e-7 if r[1] < 1.01 else 1e-10)
    for r in rows("discharge"):
        flow, choked = np_.nozzle_discharge_mass_flow(*r[:7])
        close(flow, r[7], 1e-11)
        assert choked == (r[8] == 1.0)
    for r in rows("regime"):
        assert np_.nozzle_regime(r[1], r[2], r[0]) == np_.REGIMES[int(r[3])]
    for r in rows("cstar"):
        close(np_.nozzle_characteristic_velocity(*r[:3]), r[3], 1e-11)


def test_pipeline_cases() -> None:
    """Given the 60 reference cases, when called by name, then flow and inverses agree."""
    block = REFS.split("CASES")[1]
    cases = [
        [float(x.replace("_", "")) for x in m.split(",")]
        for m in re.findall(r"\[([^\[\];]+)\]", block)
    ]
    assert len(cases) == 60
    for row in cases:
        name = np_.FORMULAS[int(row[0])]
        keys: dict[str, Any] = dict(
            zip(
                [
                    "sg",
                    "t_avg",
                    "length",
                    "diameter",
                    "p1",
                    "p2",
                    "z_avg",
                    "efficiency",
                    "viscosity",
                ],
                row[1:10],
                strict=False,
            )
        )
        q = row[10]
        close(np_.pipeline_flow(name, **keys), q, 1e-12)
        close(np_.pipeline_inlet_pressure(name, q, **keys), keys["p1"], 1e-10)
        close(np_.pipeline_diameter(name, q, **keys), keys["diameter"], 1e-10)


def test_invalid_input() -> None:
    """Given a bad input, when called, then the package error is raised."""
    with pytest.raises(FluidCompressibleError):
        np_.nozzle_choked_flow_parameter(-1.0)
    with pytest.raises(ValueError, match="formula must be one of"):
        np_.pipeline_flow("nope", sg=0.7, t_avg=280.0, length=1e5, diameter=0.3, p1=5e6, p2=2e6)
    with pytest.raises(FluidCompressibleError):
        np_.pipeline_flow(
            "weymouth", sg=-1.0, t_avg=280.0, length=1e5, diameter=0.3, p1=5e6, p2=2e6
        )
