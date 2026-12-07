# Copyright (c) 2026 Kevin J. Rice
# The tests call the private test hooks and run cargo from PATH, as the gate does.
# ruff: noqa: SLF001, S603, S607
"""Given / When / Then tests of the pyo3 package: manifest, import and error classes.

Plain pytest (this project has no pytest-bdd). Each test name is its scenario. The gate step
"Python: pyo3 package" builds python/pyo3, puts the module next to a copy of the package in
target/pyo3-site and runs this file with PYTHONPATH set to that folder.
"""

import importlib
import json
import re
import subprocess
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmfluidcompressible import _errors as ctypes_errors
from pyrmfluidcompressible._native import Detail

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
MODULE = "pyrmfluidcompressible._native_pyo3"
CLASS_NAMES = [
    name
    for name, value in vars(ctypes_errors).items()
    if isinstance(value, type) and issubclass(value, ctypes_errors.FluidCompressibleError)
]
STATUSES = [1, 2, 3, 4, 5, 6, 7, 255, 1 + 256, 1 + 512, 2 + 256 * 3, 3 + 256 * 2]


def native() -> ModuleType:
    """Import the pyo3 module."""
    return importlib.import_module(MODULE)


def ctypes_error(code: int, field: str, reason: str) -> ctypes_errors.FluidCompressibleError:
    """Return the exception that the ctypes layer raises for `code` with `field` and `reason`."""
    detail = Detail()
    detail.code = code
    detail.field = field.encode()
    detail.reason = reason.encode()
    with pytest.raises(ctypes_errors.FluidCompressibleError) as caught:
        ctypes_errors.check(code, detail)
    return caught.value


def fields(error: BaseException) -> dict:
    """Return the instance fields of an error."""
    return {key: value for key, value in vars(error).items() if not key.startswith("_")}


def assert_same_error(pyo3_error: BaseException, ctypes_error_: BaseException) -> None:
    """Class name, base names, message and every field are equal."""
    assert type(pyo3_error).__name__ == type(ctypes_error_).__name__
    assert [b.__name__ for b in type(pyo3_error).__bases__] == [
        b.__name__ for b in type(ctypes_error_).__bases__
    ]
    assert str(pyo3_error) == str(ctypes_error_)
    assert pyo3_error.args == ctypes_error_.args
    assert fields(pyo3_error) == fields(ctypes_error_)


def test_pyo3_package_builds_outside_the_root_workspace() -> None:
    """Prove the scenario of this test name.

    Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is no member, and the
    package builds with its own lockfile.
    """
    out = subprocess.run(
        ["cargo", "metadata", "--offline", "--format-version", "1", "--no-deps"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=50,
    ).stdout
    metadata = json.loads(out)
    manifests = [Path(p["manifest_path"]).resolve() for p in metadata["packages"]]
    assert (PACKAGE / "Cargo.toml").resolve() not in manifests
    assert not any(PACKAGE in m.parents for m in manifests)
    assert "python/pyo3" in tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["exclude"]
    assert (PACKAGE / "Cargo.lock").is_file()
    subprocess.run(
        [
            "cargo",
            "build",
            "--offline",
            "--locked",
            "--release",
            "--quiet",
            "--manifest-path",
            str(PACKAGE / "Cargo.toml"),
            "--target-dir",
            str(ROOT / "target" / "pyo3"),
        ],
        cwd=ROOT,
        check=True,
        timeout=55,
    )


def test_pyo3_manifest_pins_and_features() -> None:
    """Prove the scenario of this test name.

    Given python/pyo3/Cargo.toml, when its dependencies are read, then pyo3 is pinned exactly
    with abi3-py311 and extension-module, the crate is a cdylib, and no numpy.
    """
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["dependencies"]["ricemath-fluid-compressible"]["path"] == "../.."
    every = {
        **manifest.get("dependencies", {}),
        **manifest.get("dev-dependencies", {}),
        **manifest.get("build-dependencies", {}),
    }
    assert not any("numpy" in name for name in every)
    lock = (PACKAGE / "Cargo.lock").read_text()
    assert 'name = "numpy"' not in lock
    assert f'name = "pyo3"\nversion = "{pyo3["version"][1:]}"' in lock


def test_pyo3_module_imports() -> None:
    """Given the built module, when it is imported, then its name is the full name."""
    module = native()
    assert module.__name__ == MODULE


def test_pyo3_error_classes_match_ctypes_error_classes() -> None:
    """Prove the scenario of this test name.

    Given the ctypes classes, when compared with the pyo3 classes, then names, base names,
    fields and status numbers are the same.
    """
    module = native()
    assert CLASS_NAMES
    for name in CLASS_NAMES:
        ours = getattr(module, name)
        theirs = getattr(ctypes_errors, name)
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert [b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__]
        assert ours.__doc__ == theirs.__doc__
    kinds = {status: cls.__name__ for status, cls in module._KINDS.items()}
    assert kinds == {status: cls.__name__ for status, cls in ctypes_errors._KINDS.items()}
    assert module.FIRST_POSITION_CODE == ctypes_errors.FIRST_POSITION_CODE
    sample = ctypes_error(1 + 256, "mach", "must be finite")
    assert sorted(module._FIELDS) == sorted(fields(sample))


@pytest.mark.parametrize("code", STATUSES)
def test_each_status_maps_to_the_same_error_class(code: int) -> None:
    """Prove the scenario of this test name.

    Given a C status, when the pyo3 module raises it, then the exception has the class name,
    status, message and fields of the ctypes exception.
    """
    module = native()
    with pytest.raises(module.FluidCompressibleError) as caught:
        module._raise_status(code, "gamma", "must be finite and > 1")
    assert caught.value.status == code
    assert_same_error(caught.value, ctypes_error(code, "gamma", "must be finite and > 1"))


@pytest.mark.parametrize(
    ("kind", "code", "cls"),
    [
        (1, 1 + 512, "InvalidInputError"),
        (2, 2, "NoValueError"),
        (3, 3, "NoConvergenceError"),
    ],
)
def test_each_core_error_maps_to_the_same_error_class(kind: int, code: int, cls: str) -> None:
    """Prove the scenario of this test name.

    Given a Rust core error, when the pyo3 module raises it, then it is the class that the
    ctypes layer raises for the same C status, with the same fields and message.
    """
    module = native()
    with pytest.raises(module.FluidCompressibleError) as caught:
        module._raise_core_error(kind)
    error = caught.value
    assert type(error).__name__ == cls
    assert error.status == code
    assert_same_error(error, ctypes_error(code, error.name, error.reason))
    with pytest.raises(ValueError, match="no core error"):
        module._raise_core_error(9)


def test_no_unsafe_code_in_pyo3_package() -> None:
    """Prove the scenario of this test name.

    Given the pyo3 sources, then forbid(unsafe_code) is in force and the lint tables are the
    root workspace lint tables (clippy runs with -D warnings in the gate).
    """
    sources = sorted((PACKAGE / "src").rglob("*.rs"))
    assert sources
    assert "#![forbid(unsafe_code)]" in (PACKAGE / "src" / "lib.rs").read_text()
    for source in sources:
        assert not re.search(r"\bunsafe\b", source.read_text().replace("unsafe_code", ""))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["lints"]
    package = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    assert package["workspace"]["lints"] == root
    assert package["lints"] == {"workspace": True}
