# Copyright (c) 2026 Kevin J. Rice
"""Given the reference file of tests/pipe_flow, when Python calls the C library, then values agree.

The reference rows are read in place from `tests/pipe_flow/refs.rs`; no value is typed here.
"""

import re
from pathlib import Path

import pytest
from pyrmathfluidcompressible import pipe_flow

REFS = Path(__file__).resolve().parents[2] / "tests" / "pipe_flow" / "refs.rs"


def _rows(name: str) -> list[list[float]]:
    text = REFS.read_text(encoding="utf-8")
    body = text.split(f"const {name}:")[1].split("];")[0]
    return [
        [float(v.replace("_", "")) for v in row.split(",")]
        for row in re.findall(r"\[([^\[\]]+)\]", body.split("= &[", 1)[1])
    ]


def _close(got: float, want: float, tol: float) -> None:
    assert abs(got - want) <= tol * abs(want), (got, want)


def test_isothermal_replays_reference() -> None:
    """Given an isothermal row, when called, then flux and both pressures agree to 1e-9."""
    for p1, g, t, r, f, length, d, p2 in _rows("ISO"):
        flow = pipe_flow.isothermal_mass_flux(p1, p2, t, r, f, length, d)
        assert not flow.choked
        _close(flow.mass_flux, g, 1e-9)
        _close(
            pipe_flow.isothermal_outlet_pressure(p1, g, t, r, f, length, d), p2, 1e-9
        )
        _close(pipe_flow.isothermal_inlet_pressure(p2, g, t, r, f, length, d), p1, 1e-9)


def test_adiabatic_replays_reference() -> None:
    """Given an adiabatic row, when called, then Mach numbers and T2 agree to 1e-8."""
    r, t1, p1, d, f = 287.05, 300.0, 3.0e5, 0.05, 0.02
    for gamma, m1, n, m2, pr, tr in _rows("ADI"):
        flow = pipe_flow.adiabatic_mass_flux(
            gamma, p1, t1, p1 * pr, r, f * (n * d / f) / d
        )
        assert not flow.choked
        _close(flow.mach1, m1, 1e-8)
        _close(flow.mach2, m2, 1e-8)
        _close(flow.temperature2, t1 * tr, 1e-9)


def test_f32_and_volume_flow() -> None:
    """Given f32 inputs, when called, then the answer is near the f64 answer."""
    want = pipe_flow.isothermal_choke_pressure_ratio(4.0)
    _close(pipe_flow.isothermal_choke_pressure_ratio_f32(4.0), want, 1e-6)
    _close(
        pipe_flow.volumetric_flow_at_reference(2.0, 287.05, 101325.0, 273.15),
        2 * 287.05 * 273.15 / 101325.0,
        1e-14,
    )


def test_invalid_input_raises() -> None:
    """Given a zero inlet pressure, when called, then the error names `p1`."""
    with pytest.raises(ValueError) as caught:
        pipe_flow.isothermal_mass_flux(0.0, 1.0, 300.0, 287.05, 0.02, 100.0, 0.05)
    assert vars(caught.value)["name"] == "p1"
