# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON.

Run it in a fresh process: `python gil_probe.py`. The import of an extension module that does not
say `gil_used = false` turns the lock on again in a free-threaded Python.
"""

import importlib
import json
import sys
import sysconfig


def gil_enabled() -> bool:
    """Return True when the lock is on; a Python without the function always has the lock."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def free_threaded() -> bool:
    """Return True for a Python built without the lock."""
    return bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def compare(*, before: bool, after: bool, free: bool) -> bool:
    """Return True when the import left the lock as it was; a free-threaded Python has no lock."""
    if free:
        return not (before or after)
    return before == after


def main() -> None:
    """Read the state, import the package, read the state again and print it."""
    before = gil_enabled()
    importlib.import_module("pyrmathfluidcompressible")

    after = gil_enabled()
    print(json.dumps({"before": before, "after": after, "free_threaded": free_threaded()}))


if __name__ == "__main__":
    main()
