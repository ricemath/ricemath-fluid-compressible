# Copyright (c) 2026 Kevin J. Rice
"""Given / When / Then parity tests of the pyo3 module and the ctypes layer.

Each test name is its scenario. The gate step "Python: pyo3 package" runs this file with the
built module in target/pyo3-site and the C library of target/release.
"""

import ast
import importlib
import inspect
import itertools
import math
import struct
import threading
import time
from collections.abc import Callable
from pathlib import Path
from types import SimpleNamespace

import pyrmathfluidcompressible as package
from pyrmathfluidcompressible import _errors as ctypes_errors
from pyrmathfluidcompressible._functions import FUNCTIONS, TABLE, Regime

# The package re-exports the pyo3 module when it imports: take the ctypes layer from its modules.
ctypes_layer = SimpleNamespace(**vars(ctypes_errors), **FUNCTIONS, Regime=Regime)

MODULE = "pyrmathfluidcompressible._native_pyo3"
native = importlib.import_module(MODULE)
STUBS = Path(package.__file__).with_name("_native_pyo3.pyi")
# Names of the ctypes layer that belong to its library loader, not to the C interface.
LOADER_NAMES = {"LibraryNotFoundError"}
ERROR_NAMES = [
    n
    for n, v in vars(ctypes_errors).items()
    if isinstance(v, type) and issubclass(v, BaseException)
]
# Sample values of each float argument: in range, at the edges and out of range.
SAMPLES = (-1.0, 0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0, math.nan)
GAMMAS = (1.4, 0.5)
CODES = (0, 1, 2)


def outcome(function: Callable[..., float], args: tuple[float, ...]) -> tuple[object, ...]:
    """Return the result bits, or the error class name, status, message and fields."""
    try:
        value = function(*args)
    except ctypes_errors.FluidCompressibleError as e:
        return ("error", type(e).__name__, e.status, str(e), vars(e))
    except native.FluidCompressibleError as e:
        return ("error", type(e).__name__, e.status, str(e), vars(e))
    assert type(value) is float
    return ("value", struct.pack("<d", value))


def inputs(params: tuple[str, ...]) -> list[tuple[float, ...]]:
    """Every combination of the sample values for `params`."""
    pools = [
        CODES if p in {"regime", "branch"} else GAMMAS if p == "gamma" else SAMPLES for p in params
    ]
    return list(itertools.product(*pools))


def test_every_ctypes_public_name_exists_in_pyo3() -> None:
    """Given both layers, when the public names are compared, then pyo3 has each one."""
    public = set(vars(package)["__all__"]) - LOADER_NAMES
    assert not sorted(n for n in public if not hasattr(native, n))
    assert len(FUNCTIONS) == 100
    assert [m.name for m in native.Regime] == [m.name for m in ctypes_layer.Regime]
    assert [int(m) for m in native.Regime] == [int(m) for m in ctypes_layer.Regime]


def test_signatures_match() -> None:
    """Given each function, then parameter names, order, kinds and defaults are equal."""
    for name in FUNCTIONS:
        ours = inspect.signature(getattr(native, name)).parameters.values()
        theirs = inspect.signature(getattr(ctypes_layer, name)).parameters.values()
        assert [(p.name, p.kind, p.default) for p in ours] == [
            (p.name, p.kind, p.default) for p in theirs
        ], name


def test_f64_and_f32_forms_match_ctypes() -> None:
    """Given both forms, when called with the same inputs, then results are bit-equal."""
    for name, params in TABLE:
        values = 0
        for suffix in ("", "_f32"):
            ours, theirs = getattr(native, name + suffix), getattr(ctypes_layer, name + suffix)
            for args in inputs(params):
                result = outcome(ours, args)
                assert result == outcome(theirs, args), (name + suffix, args)
                if result[0] == "value":
                    values += 1
                    value = ours(*args)
                    if suffix:  # the f32 form returns a value that an f32 holds exactly
                        f32 = struct.unpack("<f", struct.pack("<f", value))[0]
                        assert math.isnan(value) or f32 == value
        assert values > 0, name


def test_slice_inputs_use_the_buffer_protocol() -> None:
    """Given the ctypes layer, then it has no slice function, so pyo3 needs no buffer input.

    Every parameter of every ctypes function is a float or a regime/branch code; the day a
    slice function is added, this test fails and the buffer parity test must be written.
    """
    for name in FUNCTIONS:
        for p in inspect.signature(getattr(ctypes_layer, name)).parameters.values():
            assert p.annotation in {float, ctypes_layer.Regime | int}, (name, p)


def test_invalid_inputs_raise_the_same_error_classes() -> None:
    """Given inputs that make ctypes raise, then pyo3 raises the same class, status, message."""
    cases = [
        ("isentropic_mach_from_area_ratio", (1.4, 2.0, 2)),
        ("oblique_shock_wave_angle_f32", (1.4, 2.0, 0.1, -1)),
        ("isentropic_pressure_ratio", (1.4, math.nan)),
        ("normal_shock_mach", (0.5, 2.0)),
        ("prandtl_meyer_mach", (1.4, 10.0)),
        ("mach_angle_f32", (0.5,)),
    ]
    for name, args in cases:
        theirs = outcome(getattr(ctypes_layer, name), args)
        assert theirs[0] == "error", name
        assert outcome(getattr(native, name), args) == theirs, name
    for name in ERROR_NAMES:
        ours, theirs = getattr(native, name), getattr(ctypes_errors, name)
        assert [c.__name__ for c in ours.__mro__] == [c.__name__ for c in theirs.__mro__]


def test_gil_is_released_around_pure_math() -> None:
    """Given two threads in pyo3 math, when they run, then a third Python thread progresses."""
    stop = threading.Event()
    ticks = [0]

    def count() -> None:
        while not stop.is_set():
            ticks[0] += 1

    def work() -> None:
        # Run until told to stop, so the workers overlap the whole measuring window.
        while not stop.is_set():
            native.oblique_shock_wave_angle(1.4, 3.0, 0.3, 1)

    counter = threading.Thread(target=count)
    workers = [threading.Thread(target=work) for _ in range(2)]
    counter.start()
    deadline = time.monotonic() + 20
    while ticks[0] == 0 and time.monotonic() < deadline:
        time.sleep(0.001)
    for w in workers:
        w.start()
    before = ticks[0]
    time.sleep(0.5)
    progressed = ticks[0] - before
    stop.set()
    for w in workers:
        w.join(timeout=20)
    counter.join(timeout=5)
    assert progressed > 0


def test_stubs_match_the_pyo3_module() -> None:
    """Given the stubs, then each public function and error class has a matching stub."""
    # The pyo3 stub takes the function stubs of the ctypes stub with `from . import *`.
    own = ast.parse(STUBS.read_text()).body
    assert any(
        isinstance(n, ast.ImportFrom) and n.level == 1 and n.names[0].name == "*" for n in own
    )
    body = ast.parse(STUBS.with_name("__init__.pyi").read_text()).body + own
    functions = {n.name: n for n in body if isinstance(n, ast.FunctionDef)}
    classes = {n.name for n in body if isinstance(n, ast.ClassDef)}
    for name in ERROR_NAMES:
        assert name in classes, name
    assert "Regime" in classes
    public = [n for n, v in vars(native).items() if callable(v) and not isinstance(v, type)]
    assert len(public) >= len(FUNCTIONS)
    for name in public:
        stub = functions[name]
        names = [a.arg for a in stub.args.args]
        defaults = [ast.literal_eval(d) for d in stub.args.defaults]
        params = inspect.signature(getattr(native, name)).parameters.values()
        assert names == [p.name for p in params], name
        expected = [p.default for p in params if p.default is not inspect.Parameter.empty]
        assert defaults == expected, name
