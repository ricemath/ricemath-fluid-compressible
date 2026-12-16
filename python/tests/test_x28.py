# Copyright (c) 2026 Kevin J. Rice
"""Given each X28 function of the Rust core, then Python gives its status and result bits.

The lines come from `wasm/examples/x28_results.rs`, run by the gate; no value is typed here.
Both layers are tested: ctypes always, pyo3 when the module imports.
"""

import os
import struct
from pathlib import Path

import pytest
from pyrmathfluidcompressible import FluidCompressibleError, high_speed
from pyrmathfluidcompressible import _errors as ctypes_errors

RESULTS = os.environ.get("RICEMATH_FLUID_COMPRESSIBLE_X28_RESULTS")
LAYERS = ["ctypes"] + (["pyo3"] if high_speed._backend == "pyo3" else [])
NAMES = {number: name for name, (number, *_) in high_speed._SPECS.items()}


@pytest.mark.skipif(not RESULTS, reason="the gate step gives the Rust results")
@pytest.mark.parametrize("layer", LAYERS)
def test_status_and_bits_match_rust(layer: str, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given each Rust result line, when Python calls, then status and bits are equal."""
    if layer == "ctypes":
        monkeypatch.setattr(high_speed, "_pyo3", None)
    seen = set()
    for line in Path(str(RESULTS)).read_text(encoding="utf-8").splitlines():
        kind, number, branch, arguments, status, expected = line.split("\t")
        name = NAMES[int(number)]
        args: list[float] = [float(a) for a in arguments.split(",")]
        if high_speed._SPECS[name][2]:
            args.append(int(branch))
        function = getattr(high_speed, name + ("_f32" if kind == "f32" else ""))
        try:
            result = function(*args)
        except (FluidCompressibleError, ctypes_errors.FluidCompressibleError) as error:
            # The Rust line has the status kind; Python adds 256 * (argument position + 1).
            assert error.status & 255 == int(status), line
        else:
            values = result if isinstance(result, tuple) else (result,)
            bits = ",".join(struct.pack(">d", v).hex() for v in values)
            assert (0, bits) == (int(status), expected), line
        seen.add((kind, name))
    assert len(seen) == 2 * len(high_speed._SPECS)


@pytest.mark.parametrize("layer", LAYERS)
def test_bad_branch_is_invalid_input(layer: str, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given a branch that is not 0 or 1, when called, then the error names `branch`."""
    if layer == "ctypes":
        monkeypatch.setattr(high_speed, "_pyo3", None)
    with pytest.raises((ValueError,)) as caught:
        high_speed.oblique_shock_regular_reflection(1.4, 3.0, 0.5, 2)
    assert vars(caught.value)["name"] == "branch"
