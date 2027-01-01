# Copyright (c) 2026 Kevin J. Rice
"""Given / When / Then tests of the maturin wheel with the pyo3 module.

Each test name is its scenario. The wheel step of tools/gate.sh runs this file with the
interpreter of the fresh virtual environment where the wheel is installed, and sets
PYRMATHFLUIDCOMPRESSIBLE_WHEEL to the wheel file. The replay scenarios ('replay through pyo3 is
bit-equal', 'fallback to the ctypes layer') are in test_replay.py.
"""

import inspect
import os
import re
import struct
import tomllib
import zipfile
from pathlib import Path

import pyrmathfluidcompressible as package
import pytest
from pyrmathfluidcompressible import _errors as ctypes_errors
from pyrmathfluidcompressible._functions import FUNCTIONS

ROOT = Path(__file__).resolve().parents[2]
WHEEL = "PYRMATHFLUIDCOMPRESSIBLE_WHEEL"
MODULE = "pyrmathfluidcompressible._native_pyo3"
# The runners of the wheel workflow matrix.
PLATFORMS = {
    "ubuntu-24.04",
    "ubuntu-24.04-arm",
    "macos-15-intel",
    "macos-15",
    "windows-2025",
    "windows-11-arm",
}
ERROR_NAMES = sorted(
    n for n, v in vars(ctypes_errors).items() if isinstance(v, type) and issubclass(v, Exception)
)


def private(owner: object, name: str) -> object:
    """Return a private attribute that the wheel test checks on purpose."""
    return getattr(owner, name)


def wheel_path() -> Path:
    """Return the wheel of the gate; fail (not skip) when the variable is unset."""
    value = os.environ.get(WHEEL)
    if not value:
        pytest.fail(f"the environment variable {WHEEL} is not set")
    return Path(value)


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when the package imports, then _native_pyo3 is in use."""
    assert private(package, "_backend") == "pyo3"
    native = private(package, "_pyo3")
    assert native.__name__ == MODULE
    assert Path(native.__file__).suffix in {".so", ".pyd"}, native.__file__
    assert "site-packages" in Path(native.__file__).parts, native.__file__
    assert package.FluidCompressibleError is native.FluidCompressibleError
    assert struct.pack("d", package.mach_angle(2.0)) == struct.pack("d", native.mach_angle(2.0))
    assert package.mach_angle_f32 is native.mach_angle_f32


def test_installed_wheel_keeps_ctypes_parity() -> None:
    """Given both layers, when the public names are compared, then names, signatures match."""
    native = private(package, "_pyo3")
    assert native is not None
    for name, function in FUNCTIONS.items():
        assert hasattr(native, name), name
        # A compiled function has no Python annotations: compare names, kinds and defaults,
        # as test_bdd_pyo3_parity.py does.
        ours = inspect.signature(getattr(native, name)).parameters.values()
        theirs = inspect.signature(function).parameters.values()
        assert [(p.name, p.kind, p.default) for p in ours] == [
            (p.name, p.kind, p.default) for p in theirs
        ], name
    for name in ERROR_NAMES:
        ours, theirs = getattr(ctypes_errors, name), getattr(native, name)
        assert [c.__name__ for c in ours.__mro__] == [c.__name__ for c in theirs.__mro__], name
        assert getattr(package, name) is theirs, name


def test_wheel_contents() -> None:
    """Given pyproject.toml and the wheel, then maturin builds both layers into it."""
    config = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))
    assert config["build-system"]["build-backend"] == "maturin"
    maturin = config["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == MODULE
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["features"]["default"] == ["abi3"]
    assert manifest["features"]["abi3"] == ["pyo3/abi3-py311"]
    names = zipfile.ZipFile(wheel_path()).namelist()
    assert re.search(r"-cp311-abi3-", wheel_path().name), wheel_path().name
    native = r"pyrmathfluidcompressible/_native_pyo3[.\w-]*\.(so|pyd)"
    assert any(re.fullmatch(native, n) for n in names), names
    for layer in ("__init__.py", "_native.py", "_functions.py", "_errors.py", "py.typed"):
        assert f"pyrmathfluidcompressible/{layer}" in names, layer
    assert any(n.startswith("pyrmathfluidcompressible/_lib/") for n in names), names


def test_wheel_workflow_publishes_on_py_tag() -> None:
    """Given wheels.yml, when parsed, then it builds with maturin and has trusted publishing."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    code = [line.split(" #")[0] for line in text.splitlines() if not line.lstrip().startswith("#")]
    body = "\n".join(code)
    assert "maturin build --release --locked" in body
    assert "cibuildwheel" not in body
    platforms = set(re.findall(r"os: ([\w.-]+),", body))
    assert platforms == PLATFORMS
    assert re.search(r"uses: pypa/gh-action-pypi-publish@[0-9a-f]{40}", body)
    assert '- "py-v*"' in body
    assert "secrets" not in body.lower()
    assert "twine" not in body
    assert body.count("id-token: write") == 1
    assert body.index("id-token: write") > body.index("\n  publish:\n")


def test_docs_name_the_compiled_module() -> None:
    """Given docs/python.md, when it is read, then it states the wheel uses the pyo3 module."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    assert "The wheel uses the compiled pyo3 module `pyrmathfluidcompressible._native_pyo3`" in text
