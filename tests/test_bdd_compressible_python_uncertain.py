# Copyright (c) 2026 Kevin J. Rice
"""Given / When / Then tests of uncertain inputs in the ctypes Python binding (offline).

Feature file: tests/features/compressible_python_uncertain.feature. The library comes from
RICEMATH_FLUID_COMPRESSIBLE_LIB or target/release (build with the gate's cargo command).
"""

import ctypes
import importlib
import inspect
import math
import os
import sys
import warnings
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python"))
LIB = ROOT / "target/release/libricemath_fluid_compressible_capi.so"
os.environ.setdefault("RICEMATH_FLUID_COMPRESSIBLE_LIB", str(LIB))

_errors = importlib.import_module("pyrmathfluidcompressible._errors")
_functions = importlib.import_module("pyrmathfluidcompressible._functions")
_native = importlib.import_module("pyrmathfluidcompressible._native")
Detail, MeasuredOut, load = _native.Detail, _native.MeasuredOut, _native.load

F = _functions.FUNCTIONS
TABLE = dict(_functions.TABLE)
BASES: dict[int, float] = {}


class Aff:
    """A small offline uncertain number: nominal plus linear terms in independent unit sources."""

    def __init__(self, nominal: float, terms: dict[int, float]) -> None:
        """Store the nominal value and the linear terms."""
        self.nominal = nominal
        self.terms = terms

    @classmethod
    def new(cls, nominal: float, std_dev: float) -> "Aff":
        """Make a value with its own independent source."""
        key = len(BASES)
        BASES[key] = 1.0
        return cls(nominal, {key: std_dev})

    @property
    def std_dev(self) -> float:
        """Return the standard deviation."""
        return math.sqrt(sum(c * c * BASES[k] ** 2 for k, c in self.terms.items()))

    def covariance(self, other: "Aff") -> float:
        """Return the covariance with another value."""
        return sum(c * other.terms.get(k, 0.0) for k, c in self.terms.items())

    def _lin(self, other: object, sign: float, scale: float = 1.0) -> "Aff":
        terms = {k: c * scale for k, c in self.terms.items()}
        if isinstance(other, Aff):
            for k, c in other.terms.items():
                terms[k] = terms.get(k, 0.0) + sign * c * scale
            nominal = (self.nominal + sign * other.nominal) * scale
        else:
            nominal = (self.nominal + sign * float(other)) * scale  # type: ignore[arg-type]
        return Aff(nominal, terms)

    def __add__(self, other: object) -> "Aff":
        """Add a number or value."""
        return self._lin(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: object) -> "Aff":
        """Subtract a number or value."""
        return self._lin(other, -1.0)

    def __rsub__(self, other: object) -> "Aff":
        """Subtract from a number."""
        return (self * -1.0) + other

    def __mul__(self, scale: float) -> "Aff":
        """Scale by a number."""
        return Aff(self.nominal * scale, {k: c * scale for k, c in self.terms.items()})

    __rmul__ = __mul__


class Bare:
    """An uncertain number with no covariance accessor and no operators needed."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Store the nominal value and deviation."""
        self.nominal = nominal
        self.std_dev = std_dev


def reference_rows() -> list[tuple[str, str, float, float, float, float, float]]:
    """Read the reference rows of the generator file."""
    rows = []
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
        parts = line.split("\t")
        if line.startswith("#") or len(parts) != 10 or parts[0] not in TABLE:
            continue
        if len(TABLE[parts[0]]) < 2 or TABLE[parts[0]][:1] != ("gamma",):
            continue
        numbers = [float(parts[i]) for i in (2, 3, 4, 5, 9)]
        rows.append((parts[0], parts[1], *numbers))
    return rows


REGIMES = {"sub": 0, "super": 1, "sup": 1}


def test_plain_python_calls_remain_unchanged() -> None:
    """Scenario: Plain Python calls remain unchanged."""
    fn = F["isentropic_temperature_ratio"]
    assert str(inspect.signature(fn)) == "(gamma: float, mach: float) -> float"
    out, detail = ctypes.c_double(), Detail()
    load().rm_comp_isentropic_temperature_ratio(1.4, 0.3, ctypes.byref(out), ctypes.byref(detail))
    assert fn(1.4, 0.3).hex() == out.value.hex()
    with pytest.raises(_errors.InvalidInputError):
        fn(1.4, -1.0)
    assert "pyrmathuncertain" not in sys.modules


def test_python_propagates_measured_inputs() -> None:
    """Scenario: Python propagates measured inputs (reference rows)."""
    rows = reference_rows()
    assert len(rows) > 100
    checked = 0
    for name, branch, gamma, x, ug, ux, expected in rows:
        extra = (REGIMES[branch],) if branch in REGIMES else ()
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            try:
                got = F[name](Aff.new(gamma, ug), Aff.new(x, ux), *extra)
            except _errors.FluidCompressibleError:
                continue
        assert got.nominal.hex() == F[name](gamma, x, *extra).hex(), name
        assert got.std_dev == pytest.approx(expected, rel=1e-6, abs=1e-12), (name, gamma, x)
        checked += 1
    assert checked > 100


def test_mixed_and_exact_inputs() -> None:
    """Mixed plain and measured inputs in each position, and zero deviations."""
    only_mach = F["isentropic_temperature_ratio"](1.4, Aff.new(0.3, 0.003))
    only_gamma = F["isentropic_temperature_ratio"](Aff.new(1.4, 0.002), 0.3)
    assert only_mach.std_dev == pytest.approx(0.4 * 0.3 * 0.003, rel=1e-12)
    assert only_gamma.std_dev == pytest.approx(0.045 * 0.002, rel=1e-12)
    exact = F["isentropic_temperature_ratio"](Aff.new(1.4, 0.0), Aff.new(0.3, 0.0))
    assert exact.std_dev == 0.0
    assert exact.nominal == F["isentropic_temperature_ratio"](1.4, 0.3)


def test_python_preserves_correlations_across_calls() -> None:
    """Scenario: Python preserves correlations across calls."""
    shared = Aff.new(0.3, 0.01)
    a = F["isentropic_temperature_ratio"](1.4, shared)
    b = F["isentropic_temperature_ratio"](1.4, shared)
    assert (a - b).std_dev == 0.0
    c = F["isentropic_pressure_ratio"](1.4, shared)
    step = 1e-6

    def slope(n: str) -> float:
        return (F[n](1.4, 0.3 + step) - F[n](1.4, 0.3 - step)) / (2 * step)

    difference = slope("isentropic_pressure_ratio") - slope("isentropic_temperature_ratio")
    expected = abs(difference) * 0.01
    assert (c - a).std_dev == pytest.approx(expected, rel=1e-6)
    # Two inputs linked by one source: the covariance accessor reaches C as a correlation.
    source = Aff.new(0.0, 1.0)
    gamma = source * 0.01 + 1.4
    mach = source * 0.02 + 0.3
    got = F["isentropic_temperature_ratio"](gamma, mach)
    assert got.std_dev == pytest.approx(abs(0.09 / 2 * 0.01 + 0.4 * 0.3 * 0.02), rel=1e-9)


def test_python_rejects_invalid_uncertainty_inputs() -> None:
    """Scenario: Python rejects invalid uncertainty inputs."""
    fn = F["isentropic_temperature_ratio"]
    for bad in (-0.1, math.inf, math.nan):
        with pytest.raises(_errors.BadStdDevError) as caught:
            fn(1.4, Bare(0.3, bad))
        assert caught.value.name == "std_dev"
        assert isinstance(caught.value, _errors.FluidCompressibleError)
    with pytest.raises(_errors.InvalidInputError):
        fn(1.4, Bare(-1.0, 0.01))
    with pytest.raises(TypeError, match="batch"):
        fn(1.4, [Bare(0.3, 0.01), Bare(0.4, 0.01)])


def test_python_warns_near_limits_and_corners() -> None:
    """Scenario: Python warns near limits and corners."""
    assert issubclass(_errors.NearLimitWarning, UserWarning)
    with pytest.warns(_errors.NearLimitWarning, match="mach") as record:
        got = F["isentropic_temperature_ratio"](1.4, Aff.new(0.01, 0.02))
    assert len(record) == 1
    assert math.isfinite(got.nominal)


def test_python_preserves_complete_corner_gradients() -> None:
    """Scenario: Python preserves complete corner gradients (agrees with C propagate)."""
    name = "fanno_friction_parameter"
    values, stds = (ctypes.c_double * 2)(1.4, 1.0), (ctypes.c_double * 2)(0.0, 0.0001)
    out, grad, detail = MeasuredOut(), (ctypes.c_double * 2)(), Detail()
    propagate = getattr(load(), f"rm_comp_{name}_propagate")
    code = propagate(values, stds, None, ctypes.byref(out), grad, ctypes.byref(detail))
    assert code == 0
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        got = F[name](1.4, Aff.new(1.0, 0.0001))
    assert got.nominal == out.value
    assert got.std_dev == pytest.approx(out.std_dev, rel=1e-12)


def test_python_reports_jump_outputs() -> None:
    """Scenario: Python reports jump outputs (one output: the binding error)."""
    with pytest.raises(_errors.UnavailableError) as caught:
        F["isentropic_mach_from_area_ratio"](1.4, Aff.new(1.0, 0.01), 0)
    assert caught.value.kind_name == "unavailable"
    assert isinstance(caught.value, _errors.FluidCompressibleError)


def test_python_preserves_api_and_execution_guardrails() -> None:
    """Scenario: Python preserves API and execution guardrails."""
    stub = (ROOT / "python/pyrmathfluidcompressible/__init__.pyi").read_text()
    name = "isentropic_temperature_ratio"
    plain = f"@overload\ndef {name}(gamma: float, mach: float) -> float: ..."
    uncertain = f"@overload\ndef {name}(gamma: float | _U, mach: float | _U) -> _U: ..."
    assert stub.index(plain) < stub.index(uncertain)
