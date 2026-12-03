# Copyright (c) 2026 Kevin J. Rice
"""Concurrent calls must have the same result bits and errors as serial calls."""

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_fluid_compressible as package

from .test_replay import TABLE, Line, bits, call_arguments, read_lines, results_path

REPETITIONS = 4
TIME_LIMIT = 20


def outcome(line: Line) -> tuple[str, ...] | tuple[type[Exception], int, str]:
    """Capture result bits or the error class, status and input name of one call."""
    name = line.function + ("_f32" if line.kind == "f32" else "")
    try:
        return (bits(getattr(package, name)(*call_arguments(line))),)
    except package.FluidCompressibleError as error:
        return type(error), error.status, error.name


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every row runs four times, then serial bits match."""
    started = monotonic()
    lines, end = read_lines(results_path())
    assert lines
    assert len(lines) == end
    assert {line.function for line in lines} == TABLE.keys()
    assert {line.kind for line in lines} == {"f64", "f32"}
    assert any(line.status == 0 for line in lines)
    assert any(line.status != 0 for line in lines)
    serial = [outcome(line) for line in lines]
    # The C library has no state. Each call makes its own detail struct;
    # ctypes.CDLL releases the interpreter lock while the native call runs.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for repeat in range(REPETITIONS):
            for line, want, got in zip(lines, serial, executor.map(outcome, lines), strict=True):
                assert got == want, f"repeat {repeat}: {line} serial {want}, threaded {got}"
    assert monotonic() - started < TIME_LIMIT
