# Copyright (c) 2026 Kevin J. Rice
"""Four threads must give the same result bits as one thread, and the import must keep the GIL off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pyrmathfluidcompressible as package

from .test_replay import Line, bits, call_arguments, read_lines, results_path

THREADS = 4


def outcome(line: Line) -> tuple[str, ...] | tuple[type[Exception], int, str]:
    """Capture result bits or the error class, status and input name of one call."""
    name = line.function + ("_f32" if line.kind == "f32" else "")
    try:
        return (bits(getattr(package, name)(*call_arguments(line))),)
    except package.FluidCompressibleError as error:
        return type(error), error.status, error.name


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when four threads run them, then each result has the serial bits."""
    lines, _ = read_lines(results_path())
    assert lines
    serial = [outcome(line) for line in lines]
    with ThreadPoolExecutor(max_workers=THREADS) as executor:
        threaded = list(executor.map(outcome, lines))
    for line, want, got in zip(lines, serial, threaded, strict=True):
        assert got == want, f"{line}: serial {want}, threaded {got}"


def test_import_keeps_the_gil_off() -> None:
    """Given a free-threaded run with the GIL off, when the package imports, then it stays off."""
    probe = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "if check is None or check():\n"
        "    print('SKIP')\n"
        "else:\n"
        "    import pyrmathfluidcompressible\n"
        "    assert not sys._is_gil_enabled(), 'the import turned the GIL on'\n"
        "    print('OK')\n"
    )
    done = subprocess.run([sys.executable, "-c", probe], capture_output=True, text=True, check=False)
    assert done.returncode == 0, done.stdout + done.stderr
    assert done.stdout.strip() in {"OK", "SKIP"}
