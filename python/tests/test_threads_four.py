# Copyright (c) 2026 Kevin J. Rice
"""Check four-thread result bits and preservation of the disabled GIL."""

import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from .test_replay import read_lines, results_path
from .test_threads import outcome

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
from check_c_exports import _run_command



THREADS = 4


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
    done = _run_command([sys.executable, "-c", probe], check=False)
    assert done.returncode == 0, done.stdout + done.stderr
    assert done.stdout.strip() in {"OK", "SKIP"}
