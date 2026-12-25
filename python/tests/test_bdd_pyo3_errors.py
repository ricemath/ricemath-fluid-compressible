# Copyright (c) 2026 Kevin J. Rice
"""Given / When / Then tests of the pyo3 package; each test name is its scenario.

The gate step "Python: pyo3 package" builds python/pyo3, puts the module next to a copy of the
package in target/pyo3-site and runs this file with PYTHONPATH set to that folder.
"""

import asyncio
import importlib
import json
import os
import re
import shutil
import tomllib
from pathlib import Path

import pytest
from pyrmathfluidcompressible import _errors as ctypes_errors
from pyrmathfluidcompressible._native import Detail

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
MODULE = "pyrmathfluidcompressible._native_pyo3"
CARGO_BIN = shutil.which("cargo") or "cargo"


def run_process(args: list[str], cwd: Path, env: dict[str, str] | None = None) -> bytes:
    """Run a fixed command with asyncio, require status 0 and return its stdout."""

    async def go() -> bytes:
        child = await asyncio.create_subprocess_exec(
            *args, cwd=cwd, env=env, stdout=asyncio.subprocess.PIPE
        )
        out, _ = await asyncio.wait_for(child.communicate(), 55)
        assert child.returncode == 0, f"{args} exited with {child.returncode}"
        return out

    return asyncio.run(go())


def private(owner: object, name: str) -> object:
    """Return a private attribute that a parity test compares on purpose."""
    return getattr(owner, name)
native = importlib.import_module(MODULE)


def ctypes_error(code: int, field: str, reason: str) -> BaseException:
    """Return the exception that the ctypes `check` raises for `code`, `field` and `reason`."""
    detail = Detail(code=code, field=field.encode(), reason=reason.encode())
    with pytest.raises(ctypes_errors.FluidCompressibleError) as caught:
        ctypes_errors.check(code, detail)
    return caught.value


def assert_same_error(ours: BaseException, theirs: BaseException) -> None:
    """Class name, base names, message, args and every instance field are equal."""
    assert [c.__name__ for c in type(ours).__mro__] == [c.__name__ for c in type(theirs).__mro__]
    assert (str(ours), ours.args, vars(ours)) == (str(theirs), theirs.args, vars(theirs))


def test_pyo3_package_builds_outside_the_root_workspace() -> None:
    """Given the root Cargo.toml, then python/pyo3 is no member and builds with its lockfile."""
    metadata = run_process(
        [CARGO_BIN, "--offline", "--quiet", "metadata", "--format-version", "1", "--no-deps"], ROOT
    )
    manifests = [Path(p["manifest_path"]).resolve() for p in json.loads(metadata)["packages"]]
    assert not any(m == PACKAGE / "Cargo.toml" or PACKAGE in m.parents for m in manifests)
    assert "python/pyo3" in tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["exclude"]
    assert (PACKAGE / "Cargo.lock").is_file()
    env = {**os.environ, "CARGO_TARGET_DIR": str(ROOT / "target" / "pyo3")}
    run_process([CARGO_BIN, "--offline", "--quiet", "build", "--locked", "--release"], PACKAGE, env)


def test_pyo3_manifest_pins_and_features() -> None:
    """Given python/pyo3/Cargo.toml, then pyo3 is pinned with its features, cdylib, no numpy."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert set(pyo3["features"]) == {"extension-module"}
    assert manifest["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["dependencies"]["ricemath-fluid-compressible"]["path"] == "../.."
    names = [n for key in ("dependencies", "dev-dependencies") for n in manifest.get(key, {})]
    assert not any("numpy" in name for name in names)
    lock = (PACKAGE / "Cargo.lock").read_text()
    assert 'name = "numpy"' not in lock
    assert f'name = "pyo3"\nversion = "{pyo3["version"][1:]}"' in lock


def test_pyo3_module_imports() -> None:
    """Given the built module, when it is imported, then its name is the full name."""
    assert native.__name__ == MODULE


def test_pyo3_error_classes_match_ctypes_error_classes() -> None:
    """Given the ctypes classes, then the pyo3 classes have the same names, bases and fields."""
    names = [n for n, v in vars(ctypes_errors).items() if isinstance(v, type)]
    names = [n for n in names if issubclass(getattr(ctypes_errors, n), BaseException)]
    assert "FluidCompressibleError" in names
    for name in names:
        ours, theirs = getattr(native, name), getattr(ctypes_errors, name)
        assert [c.__name__ for c in ours.__mro__] == [c.__name__ for c in theirs.__mro__]
        assert ours.__doc__ == theirs.__doc__
    assert {k: c.__name__ for k, c in private(native, "_KINDS").items()} == {
        k: c.__name__ for k, c in private(ctypes_errors, "_KINDS").items()
    }
    assert native.FIRST_POSITION_CODE == ctypes_errors.FIRST_POSITION_CODE
    fields = vars(ctypes_error(257, "mach", "must be finite"))
    assert sorted(private(native, "_FIELDS")) == sorted(fields)


@pytest.mark.parametrize("code", [1, 2, 3, 4, 5, 6, 7, 255, 257, 513, 2 + 768, 3 + 512])
def test_each_status_maps_to_the_same_error_class(code: int) -> None:
    """Given a C status, when pyo3 raises it, then class, status, message and fields match."""
    with pytest.raises(native.FluidCompressibleError) as caught:
        private(native, "_raise_status")(code, "gamma", "must be finite and > 1")
    assert caught.value.status == code
    assert_same_error(caught.value, ctypes_error(code, "gamma", "must be finite and > 1"))


@pytest.mark.parametrize(
    ("kind", "code", "cls"),
    [(1, 1 + 512, "InvalidInputError"), (2, 2, "NoValueError"), (3, 3, "NoConvergenceError")],
)
def test_each_core_error_maps_to_the_same_error_class(kind: int, code: int, cls: str) -> None:
    """Given a Rust core error, when pyo3 raises it, then it is the ctypes class of its status."""
    with pytest.raises(native.FluidCompressibleError) as caught:
        private(native, "_raise_core_error")(kind)
    error = caught.value
    assert (type(error).__name__, error.status) == (cls, code)
    assert_same_error(error, ctypes_error(code, error.name, error.reason))
    with pytest.raises(ValueError, match="no core error"):
        private(native, "_raise_core_error")(9)


def test_no_unsafe_code_in_pyo3_package() -> None:
    """Given the pyo3 sources, then forbid(unsafe_code) holds and the lints are the root lints."""
    assert "#![forbid(unsafe_code)]" in (PACKAGE / "src" / "lib.rs").read_text()
    for source in (PACKAGE / "src").rglob("*.rs"):
        assert not re.search(r"\bunsafe\b", source.read_text().replace("unsafe_code", ""))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["lints"]
    package = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    assert (package["workspace"]["lints"], package["lints"]) == (root, {"workspace": True})
