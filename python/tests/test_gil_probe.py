# Copyright (c) 2026 Kevin J. Rice
"""The compiled module says gil_used = false: the import does not turn the lock on."""

import json
import subprocess
import sys
from pathlib import Path

from .gil_probe import compare, free_threaded

PROBE = Path(__file__).resolve().with_name("gil_probe.py")


def test_import_keeps_the_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is as expected."""
    done = subprocess.run(  # noqa: S603
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True, timeout=50
    )
    state = json.loads(done.stdout.strip().splitlines()[-1])
    assert compare(
        before=state["before"], after=state["after"], free=state["free_threaded"]
    )
    if free_threaded():
        assert state["before"] is False
        assert state["after"] is False


def test_compare_refuses_a_wrong_pair() -> None:
    """Given a pair that changed, or a lock on a free-threaded Python, then compare is False."""
    assert compare(before=True, after=True, free=False)
    assert compare(before=False, after=False, free=True)
    assert not compare(before=False, after=True, free=False)
    assert not compare(before=False, after=True, free=True)
    assert not compare(before=True, after=True, free=True)
