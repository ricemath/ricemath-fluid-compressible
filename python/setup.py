# Copyright (c) 2026 Kevin J. Rice
"""Build hooks of the wheel `pyrmathfluidcompressible`: the C library of `capi/` goes inside.

`build_py` runs `cargo build --release --locked -p ricemath-fluid-compressible-capi` in the
repository root and copies the shared library into the build copy of
`pyrmathfluidcompressible/_lib/`. The wheel is a platform wheel `py3-none-<platform>`: the
library is native code, but the Python side is ctypes and does not depend on the Python ABI.
"""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools older than 70.1
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
PACKAGE = "pyrmathfluidcompressible"
CRATE = "ricemath-fluid-compressible-capi"


def library_name() -> str:
    """File name of the C library on the build platform."""
    if sys.platform == "win32":
        return "ricemath_fluid_compressible_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_fluid_compressible_capi.dylib"
    return "libricemath_fluid_compressible_capi.so"


def release_dir() -> Path:
    """`target/release/`, or `target/<triple>/release/` when `CARGO_BUILD_TARGET` is set."""
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
    if not target_dir.is_absolute():
        target_dir = ROOT / target_dir
    triple = os.environ.get("CARGO_BUILD_TARGET")
    return target_dir / triple / "release" if triple else target_dir / "release"


class BuildPyWithLibrary(build_py):
    """`build_py` that also builds the C library and copies it into `_lib/`."""

    def run(self) -> None:
        """Copy the Python files, build the C library with cargo and copy it into `_lib/`."""
        super().run()
        # cargo runs in the repository root, so that it reads `.cargo/config.toml` there.
        previous = Path.cwd()
        os.chdir(ROOT)
        try:
            self.spawn(["cargo", "build", "--release", "--locked", "-p", CRATE])
        finally:
            os.chdir(previous)
        source = release_dir() / library_name()
        if not source.is_file():
            message = f"cargo did not produce {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / PACKAGE / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag `py3-none-<platform>`: native library, no Python ABI dependency."""

    def finalize_options(self) -> None:
        """Mark the wheel as not pure, because it holds a native library."""
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self) -> tuple[str, str, str]:
        """Return `py3`, `none` and the platform tag of the build."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with native code, so that the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Return True, so that setuptools builds a platform wheel."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
)
